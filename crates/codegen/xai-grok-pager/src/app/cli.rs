pub use crate::headless::OutputFormat;
use clap::{ArgAction, CommandFactory, Parser, Subcommand, ValueHint};
use clap_complete::Shell;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
/// Fields `grok update` and `grok install <version>` both pass to the updater.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRequest {
    pub check: bool,
    pub json: bool,
    pub force_reinstall: bool,
    pub version: Option<String>,
    pub alpha: bool,
    pub stable: bool,
    pub enterprise: bool,
    pub trigger: Option<String>,
    pub auto: bool,
}

impl Command {
    /// `grok install <version>` is `grok update --version <version>` with no other flags.
    pub fn to_update_request(&self) -> Option<UpdateRequest> {
        match self {
            Self::Update {
                check,
                json,
                force_reinstall,
                version,
                alpha,
                stable,
                enterprise,
                trigger,
                auto,
            } => Some(UpdateRequest {
                check: *check,
                json: *json,
                force_reinstall: *force_reinstall,
                version: version.clone(),
                alpha: *alpha,
                stable: *stable,
                enterprise: *enterprise,
                trigger: trigger.clone(),
                auto: *auto,
            }),
            Self::Install { version } => Some(UpdateRequest {
                check: false,
                json: false,
                force_reinstall: false,
                version: Some(version.clone()),
                alpha: false,
                stable: false,
                enterprise: false,
                trigger: None,
                auto: false,
            }),
            _ => None,
        }
    }
}

/// Top-level commands for the pager binary.
#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// Run Grok without the interactive UI
    Agent(Box<AgentArgs>),
    /// Show the configuration Grok discovers for this directory
    Inspect {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Check terminal, clipboard, color, and input support without starting Grok
    Doctor(crate::doctor_cmd::DoctorArgs),
    /// Manage running leader processes
    Leader(LeaderMgmtArgs),
    /// Manage the leader's worker door.
    /// `cursor-worker` is the previous name.
    #[command(alias = "cursor-worker")]
    Worker(WorkerArgs),
    /// Sign out and clear cached credentials
    Logout,
    /// Sign in to Grok
    Login {
        /// Ignored (kept for backwards compatibility). OAuth2 is now the only auth method.
        #[arg(long, hide = true)]
        legacy: bool,
        /// Use Grok OAuth via auth.x.ai.
        #[arg(long = "oauth", alias = "oidc", conflicts_with_all = ["device_auth"])]
        oauth: bool,
        /// Use device-code authentication for headless/remote environments.
        #[arg(
            long = "device-auth",
            visible_alias = "device-code",
            conflicts_with_all = ["oauth"]
        )]
        device_auth: bool,
        /// Authenticate for remote development environments (hidden).
        /// Field is always present so match arms stay feature-unification-safe; clap registers `--devbox` only when that feature is enabled (`arg(skip)` otherwise → always false).
        #[arg(skip)]
        devbox: bool,
    },
    /// Manage MCP server configurations
    Mcp(crate::mcp_cmd::McpArgs),
    /// Manage plugins and marketplace sources
    Plugin(crate::plugin_cmd::PluginArgs),
    /// Manage cross-session memory
    Memory(crate::memory_cmd::MemoryArgs),
    /// List available models and exit
    Models,
    /// List, search, or restore sessions
    Sessions(crate::sessions_cmd::SessionsArgs),
    /// Print persisted token and cost usage for a session
    Usage(crate::usage_cmd::UsageArgs),
    /// Fetch and install managed configuration
    Setup {
        /// Print the fetched configuration as JSON instead of installing it; writes nothing to ~/.grok.
        #[arg(long)]
        json: bool,
    },
    /// Run any command with local clipboard support (forwards OSC 52 to the system clipboard).
    #[cfg_attr(not(any(unix, windows)), command(hide = true))]
    #[command(long_about = "\
Run any command inside a local PTY that forwards its clipboard to yours.

Wraps an arbitrary command (for example `docker exec`, `kubectl exec`, or a
remote shell) in a local pseudo-terminal, intercepts OSC 52 clipboard escape
sequences from its output, and writes them to your local system clipboard. This
makes copy work when the program runs somewhere that cannot reach your
clipboard (containers, SSH) and your terminal does not handle OSC 52 itself
(for example Apple Terminal). The wrapped command's terminal is also kept in
sync with your window size.

Examples:
  grok wrap docker exec -it my-container bash
  grok wrap kubectl exec -it my-pod -- bash

See ~/.grok/README.md for more information.
")]
    Wrap(WrapArgs),
    /// Export a session transcript as Markdown
    Export(crate::export_cmd::ExportArgs),
    /// Export or upload session trace data
    Trace(crate::trace_cmd::TraceArgs),
    /// Check for updates or install a specific version
    Update {
        /// Check for updates without installing.
        #[arg(long)]
        check: bool,
        /// Emit machine-readable JSON output (for --check).
        #[arg(long)]
        json: bool,
        /// Force re-download and install even if already up to date.
        #[arg(long)]
        force_reinstall: bool,
        /// Install a specific version (e.g. 0.1.150 or 0.1.151-alpha.2).
        #[arg(long)]
        version: Option<String>,
        /// Switch to the alpha release channel (faster updates, may have bugs).
        #[arg(long, conflicts_with_all = ["stable", "enterprise"])]
        alpha: bool,
        /// Switch to the stable release channel (default, weekly releases).
        #[arg(long, conflicts_with_all = ["alpha", "enterprise"])]
        stable: bool,
        /// Switch to the enterprise release channel.
        #[arg(long, conflicts_with_all = ["alpha", "stable"], hide = true)]
        enterprise: bool,
        /// Internal: what spawned this `grok update` (`user_command`, `auto_background`, `leader_converge`). Hidden.
        #[arg(long, hide = true)]
        trigger: Option<String>,
        /// Internal compat alias for `--trigger=auto_background` (older parents still spawn children with it).
        #[arg(long, hide = true)]
        auto: bool,
    },
    /// Install one version. Alias of `update --version <version>`.
    Install {
        /// Version to install (for example `1.0.97` or `1.0.151-alpha.2`).
        version: String,
    },
    /// Print version information
    #[command(visible_alias = "v")]
    Version {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Generate shell completion scripts (bash, zsh, fish, powershell, ...)
    Completions {
        /// Target shell
        #[arg(value_enum)]
        shell: Shell,
    },
    /// Manage git worktrees
    Worktree(crate::worktree_cmd::WorktreeArgs),
    /// Show what the grok home (~/.grok) uses on disk
    #[command(name = "du", visible_alias = "disk-usage")]
    DiskUsage(crate::disk_usage_cmd::DiskUsageArgs),
    /// Expose this workspace to the Computer Hub (via the leader).
    ///
    /// Disabled by default and enabled server-side per account; set `GROK_WORKSPACE_COMMAND=1` to enable it locally for testing.
    #[command(hide = true)]
    Workspace(WorkspaceMgmtArgs),
    /// Open the Agent Dashboard view at startup.
    /// The dashboard shows every session, top-level and subagents.
    /// Disabled when `[dashboard].enabled = false` in `~/.grok/config.toml` or when the `GROK_AGENT_DASHBOARD=0` env var is set.
    Dashboard,
    /// Print this message or the help of the given subcommand(s)
    Help {
        /// Print help for the subcommand(s).
        #[arg(value_name = "COMMAND", num_args = 0..)]
        command: Vec<String>,
    },
}
/// Arguments for the `wrap` subcommand: the command to run, then its args.
#[derive(Debug, clap::Args, Clone)]
pub struct WrapArgs {
    /// Command to run, followed by its arguments (e.g. `docker exec -it my-container bash`).
    /// On Unix a single quoted string or an aliased command runs via `$SHELL -i -c`.
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "CMD"
    )]
    pub command: Vec<String>,
}
/// Targets a running leader process by PID (used by `grok leader` / `grok workspace`).
#[derive(Debug, clap::Args, Clone, Default)]
pub struct LeaderTargetArgs {
    /// Leader process ID from `grok leader list`.
    #[arg(long)]
    pub pid: Option<u32>,
}
#[derive(Debug, clap::Args, Clone)]
pub struct LeaderMgmtArgs {
    #[command(subcommand)]
    pub command: LeaderMgmtCommand,
}
#[derive(Debug, Subcommand, Clone)]
pub enum LeaderMgmtCommand {
    /// List running leader processes
    List {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Show details for a leader process
    Info {
        #[command(flatten)]
        target: LeaderTargetArgs,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Stop all running leader processes
    Kill,
}
#[derive(Debug, clap::Args, Clone)]
pub struct WorkerArgs {
    #[command(subcommand)]
    pub command: WorkerCommand,
}
#[derive(Debug, Subcommand, Clone)]
pub enum WorkerCommand {
    /// Register this leader as a worker.
    Start {
        /// Display name. The hostname when omitted.
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
        /// Repository directory to offer. Repeatable. The first is the working directory.
        #[arg(long = "dir", value_name = "DIR", action = ArgAction::Append)]
        dirs: Vec<PathBuf>,
        /// Cap on concurrently claimed agents.
        #[arg(long, value_name = "N")]
        max_agents: Option<u32>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Force leader mode for this command.
        #[arg(long, conflicts_with = "no_leader")]
        leader: bool,
        /// Refuse to start even when config enables leader mode.
        #[arg(long, conflicts_with = "leader")]
        no_leader: bool,
    },
    /// Stop the worker door.
    Stop {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Show worker door status.
    Status {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Print controller ids attached to worker claims.
    Controller {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}
/// Build the leader start payload from `grok worker start` flags.
/// Cloud-pool fields are not here: the control protocol has no such arguments.
pub fn worker_start_payload(
    name: Option<String>,
    dirs: &[PathBuf],
    max_agents: Option<u32>,
) -> xai_grok_shell::leader::CursorWorkerStartArgs {
    xai_grok_shell::leader::CursorWorkerStartArgs {
        name,
        worker_dirs: dirs.iter().map(|dir| dir.display().to_string()).collect(),
        max_agents,
    }
}
#[derive(Debug, clap::Args, Clone)]
pub struct WorkspaceMgmtArgs {
    #[command(subcommand)]
    pub command: WorkspaceMgmtCommand,
}
#[derive(Debug, Subcommand, Clone)]
pub enum WorkspaceMgmtCommand {
    /// Start (or update) the workspace-to-hub exposure.
    Start(WorkspaceStartArgs),
    /// Drain and disconnect from the hub, keeping the exposure warm.
    Pause {
        #[command(flatten)]
        target: LeaderTargetArgs,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Reconnect a paused exposure to the hub.
    Resume {
        #[command(flatten)]
        target: LeaderTargetArgs,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Stop exposing the workspace (the leader keeps running).
    Stop {
        #[command(flatten)]
        target: LeaderTargetArgs,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Restart the exposure (stop, then start with the given options).
    Restart(WorkspaceStartArgs),
    /// Show the current workspace-exposure status.
    #[command(visible_alias = "list")]
    Status {
        #[command(flatten)]
        target: LeaderTargetArgs,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}
#[derive(Debug, clap::Args, Clone)]
pub struct WorkspaceStartArgs {
    /// Computer Hub WebSocket URL (default: `[hub].url`, then the prod hub).
    #[arg(long, value_name = "URL")]
    pub hub_url: Option<String>,
    /// Workspace root directory to expose. Defaults to the current directory.
    #[arg(long, value_name = "DIR", value_hint = ValueHint::DirPath)]
    pub cwd: Option<PathBuf>,
    /// Force leader mode for this command, overriding config.
    #[arg(long, conflicts_with = "no_leader")]
    pub leader: bool,
    /// Refuse to start even when config enables leader mode.
    #[arg(long, conflicts_with = "leader")]
    pub no_leader: bool,
    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}
/// Arguments for the `agent` subcommand.
#[derive(Debug, clap::Args, Clone)]
pub struct AgentArgs {
    /// Run authentication before starting the agent
    #[arg(
        long = "reauth",
        visible_alias = "--reauthenticate",
        default_value = "false"
    )]
    pub reauthenticate: bool,
    /// Model ID to use
    #[arg(short = 'm', long = "model", value_name = "MODEL")]
    pub model: Option<String>,
    /// Reasoning effort for reasoning models
    #[clap(
        long = "reasoning-effort",
        visible_alias = "effort",
        value_name = "EFFORT",
        overrides_with = "reasoning_effort"
    )]
    pub reasoning_effort: Option<String>,
    /// Auto-approve all tool executions for this launch. The interactive /always-approve setting is saved to config.
    #[arg(long = "always-approve", alias = "yolo")]
    pub yolo: bool,
    /// Path to an agent profile file.
    #[arg(long = "agent-profile", value_name = "PATH")]
    pub agent_profile: Option<PathBuf>,
    /// Load a plugin from this directory for this process only (repeatable).
    /// Highest-priority plugin scope; always trusted: hooks and MCP servers activate without a prompt.
    /// Used by the Agent SDKs to inject per-connection plugins.
    #[arg(long = "plugin-dir", value_name = "DIR", value_hint = ValueHint::DirPath)]
    pub plugin_dirs: Vec<PathBuf>,
    /// Connect to a shared leader process instead of starting a new agent.
    /// Allows multiple clients to share one backend.
    /// Defaults to [cli] use_leader in config.toml.
    #[arg(long, conflicts_with = "no_leader")]
    pub leader: bool,
    /// Start a new agent even when config enables leader mode.
    #[arg(long, conflicts_with = "leader")]
    pub no_leader: bool,
    #[command(flatten)]
    pub headless: HeadlessArgs,
    /// Override the CLI chat proxy base URL.
    #[arg(long = "cli-chat-proxy-base-url")]
    pub cli_chat_proxy_base_url: Option<String>,
    /// Override the public xAI API base URL.
    #[arg(long = "xai-api-base-url")]
    pub xai_api_base_url: Option<String>,
    /// Agent runtime mode
    #[command(subcommand)]
    pub mode: Option<AgentCmd>,
}
impl AgentArgs {
    /// Canonicalized `--plugin-dir` paths, warning to stderr and skipping anything that isn't an existing directory.
    /// stderr is safe: JSON-RPC uses stdout.
    pub fn canonical_plugin_dirs(&self) -> Vec<PathBuf> {
        self.plugin_dirs
            .iter()
            .filter_map(|p| match dunce::canonicalize(p) {
                Ok(canonical) if canonical.is_dir() => Some(canonical),
                Ok(_) => {
                    eprintln!(
                        "grok: --plugin-dir {}: not a directory; skipping",
                        p.display()
                    );
                    None
                }
                Err(e) => {
                    eprintln!("grok: --plugin-dir {}: {e}; skipping", p.display());
                    None
                }
            })
            .collect()
    }
}
/// Agent sub-subcommands.
#[derive(Debug, Subcommand, Clone)]
pub enum AgentCmd {
    /// Run the agent over stdio
    Stdio,
    /// Run the agent headlessly over the Grok WebSocket relay
    Headless(HeadlessArgs),
    /// Run the agent as a WebSocket server
    Serve(ServeArgs),
    /// Run as the shared leader process for other clients
    Leader(LeaderArgs),
}
/// WebSocket URL override arguments, used by headless / leader / serve modes.
#[derive(Debug, clap::Args, Clone, Default)]
pub struct HeadlessArgs {
    #[arg(long = "grok-ws-origin")]
    pub grok_ws_origin: Option<String>,
    #[arg(long = "grok-ws-url")]
    pub grok_ws_url: Option<String>,
}
/// Arguments for the `agent serve` subcommand.
#[derive(Debug, clap::Args, Clone)]
pub struct ServeArgs {
    /// Address for the server to listen on
    #[arg(long, default_value = "127.0.0.1:2419")]
    pub bind: SocketAddr,
    /// Secret token for client authentication (auto-generated if not provided)
    #[arg(long, env = "GROK_AGENT_SECRET")]
    pub secret: Option<String>,
    /// Remote agent URL for proxy mode
    #[arg(long)]
    pub remote: Option<String>,
    /// Authentication and WebSocket URL overrides
    #[command(flatten)]
    pub headless: HeadlessArgs,
}
impl ServeArgs {
    /// Get the secret, generating a random one if not provided.
    pub fn get_secret(&self) -> String {
        self.secret
            .clone()
            .unwrap_or_else(|| generate_random_key(12))
    }
}
/// Generate a random alphanumeric key of the given length.
fn generate_random_key(len: usize) -> String {
    let raw = uuid::Uuid::new_v4().to_string().replace('-', "");
    raw.chars().cycle().take(len).collect()
}
/// Arguments for the `agent leader` subcommand.
#[derive(Debug, clap::Args, Clone)]
pub struct LeaderArgs {
    /// Keep the leader running after the last client disconnects.
    #[arg(long)]
    pub no_exit_on_disconnect: bool,
    /// Defer the grok.com relay WebSocket until the first headless IPC client registers.
    /// Without this flag the leader connects the relay eagerly at startup.
    /// Passed by leaders auto-spawned from interactive clients (TUI/IDE), which only need the relay if a headless client appears.
    #[arg(long)]
    pub relay_on_demand: bool,
    /// Disable periodic auto-update checks for the leader.
    #[arg(long)]
    pub no_auto_update: bool,
    /// All environment URL overrides (passed from follower process)
    #[command(flatten)]
    pub headless: HeadlessArgs,
}
#[derive(Debug, Clone, Parser)]
#[command(
    name = "grok",
    version = xai_grok_version::full_version(),
    about = "Grok Build TUI",
    disable_version_flag = true,
    disable_help_subcommand = true,
    args_override_self = true,
    next_display_order = None,
    help_template = "\
{before-help}{about-with-newline}
{usage-heading} {usage}

Arguments:
{positionals}

Options:
{options}

Commands:
{subcommands}{after-help}\
"
)]
pub struct PagerArgs {
    /// Print version
    #[arg(short = 'v', short_alias = 'V', long = "version", action = ArgAction::SetTrue)]
    pub version: bool,
    /// Working directory.
    #[arg(long)]
    pub cwd: Option<PathBuf>,
    /// Also work in this folder, in addition to the working directory (repeatable). Refused when the folder is not trusted, or when every folder of the session sits directly in one parent folder.
    #[arg(
        long = "add-dir",
        value_name = "DIR",
        action = ArgAction::Append,
        value_hint = ValueHint::DirPath
    )]
    pub add_dir: Vec<PathBuf>,
    /// Use a custom leader socket path instead of the default `~/.grok/leader.sock`.
    /// A local/branch build can thus run an isolated leader without colliding with the default one already running on the machine
    /// Name it `~/.grok/leader-*.sock` to keep `grok leader list/kill` able to find it; any other location works but won't be auto-discovered
    #[arg(
        long = "leader-socket",
        value_name = "PATH",
        global = true,
        value_hint = ValueHint::FilePath
    )]
    pub leader_socket: Option<PathBuf>,
    /// Enable debug logging.
    #[arg(long = "debug", global = true)]
    pub debug: bool,
    /// Write debug logs to FILE.
    #[arg(
        long = "debug-file",
        value_name = "FILE",
        global = true,
        value_hint = ValueHint::FilePath
    )]
    pub debug_file: Option<PathBuf>,
    /// Auto-approve all tool executions for this launch. The interactive /always-approve setting is saved to config.
    #[clap(
        long = "always-approve",
        alias = "yolo",
        alias = "dangerously-skip-permissions"
    )]
    pub yolo: bool,
    /// Trust this folder and persist the decision to the trust store.
    /// `grok --trust` trusts the folder. `grok --trust mcp` is the same grant,
    /// quoted by the MCP doctor's untrusted-folder hint.
    #[arg(
        long = "trust",
        alias = "trust-folder",
        hide = true,
        num_args = 0..=1,
        default_missing_value = "folder",
        value_name = "KIND",
        value_parser = ["folder", "mcp"]
    )]
    pub trust: Option<String>,
    /// Permission allow rule (compat aliases: --allowedTools, --allowed-tools).
    #[arg(
        long = "allow",
        alias = "allowedTools",
        visible_alias = "allowed-tools",
        value_name = "RULE",
        value_delimiter = ','
    )]
    pub allow_rules: Vec<String>,
    /// Permission deny rule (compat alias: --disallowedTools).
    #[arg(
        long = "deny",
        alias = "disallowedTools",
        value_name = "RULE",
        value_delimiter = ','
    )]
    pub deny_rules: Vec<String>,
    /// Single-turn prompt. Prints the response to stdout and exits.
    #[clap(
        short = 'p',
        long = "single",
        alias = "print",
        value_name = "PROMPT",
        allow_hyphen_values = true,
        conflicts_with_all = &["prompt_json",
        "prompt_file"]
    )]
    pub single: Option<String>,
    /// Single-turn prompt as JSON content blocks.
    #[clap(
        long = "prompt-json",
        value_name = "JSON",
        conflicts_with_all = &["single",
        "prompt_file"]
    )]
    pub prompt_json: Option<String>,
    /// Single-turn prompt from a file.
    #[clap(
        long = "prompt-file",
        value_name = "PATH",
        conflicts_with_all = &["single",
        "prompt_json"],
        value_hint = ValueHint::FilePath
    )]
    pub prompt_file: Option<PathBuf>,
    /// Image file to attach to a headless prompt (`-p`, `--prompt-file`, `--prompt-json`, or a pipe).
    /// Repeat the flag for more than one image.
    #[clap(long = "image", value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub images: Vec<PathBuf>,
    /// Send the prompt exactly as given.
    #[clap(long)]
    pub verbatim: bool,
    /// Output format for headless mode.
    #[clap(long = "output-format", value_enum, default_value = "plain")]
    pub output_format: OutputFormat,
    /// Emit incremental `stream_event` lines (text/thinking deltas) alongside whole messages.
    /// Only affects `--output-format streaming-messages-json`.
    #[clap(long = "include-partial-messages")]
    pub include_partial_messages: bool,
    /// Headless flag. Plain and `stream-json` fail before the session; JSON-shaped formats accept it.
    /// Hidden from `--help`, matching the official client.
    #[clap(long = "show-thinking", action = ArgAction::SetTrue, hide = true)]
    pub show_thinking: bool,
    /// Headless flag. Plain and `json` fail before sign-in; the stream formats accept it.
    /// Hidden from `--help`, matching the official client.
    #[clap(long = "stream-partial-output", action = ArgAction::SetTrue, hide = true)]
    pub stream_partial_output: bool,
    /// JSON Schema for structured output. When set, the model is constrained to produce JSON matching this schema.
    /// Implies --output-format json.
    /// Example: --json-schema '{"type":"object","properties":{"name":{"type":"string"}}}'
    #[clap(long = "json-schema", value_name = "SCHEMA")]
    pub json_schema: Option<String>,
    /// Model ID to use.
    #[clap(short = 'm', long = "model", value_name = "MODEL")]
    pub model: Option<String>,
    /// Reasoning effort for reasoning models
    #[clap(
        long = "reasoning-effort",
        visible_alias = "effort",
        value_name = "EFFORT",
        overrides_with = "reasoning_effort"
    )]
    pub reasoning_effort: Option<String>,
    /// Extra rules to append to the system prompt.
    #[clap(long = "rules", alias = "append-system-prompt")]
    pub rules: Option<String>,
    /// Compaction mode [summary|transcript|segments].
    /// `summary` adds no pointer; `transcript` points at the raw transcript; `segments` (default) persists per-segment markdown to grep.
    /// Sets `GROK_COMPACTION_MODE`.
    #[clap(long = "compaction-mode", value_name = "MODE", hide = true)]
    pub compaction_mode: Option<String>,
    /// Segments verbatim detail [none|minimal|balanced|verbose] (default `verbose`).
    /// Only affects `--compaction-mode segments`. Sets `GROK_COMPACTION_DETAIL`.
    #[clap(long = "compaction-detail", value_name = "DETAIL", hide = true)]
    pub compaction_detail: Option<String>,
    /// Override the agent's system prompt with a file's text, or with the value itself.
    #[clap(
        long = "system-prompt",
        value_name = "PROMPT_OR_PATH",
        conflicts_with_all = ["system_prompt_override", "system_prompt_file"]
    )]
    pub system_prompt: Option<String>,
    /// Override the agent's system prompt with the text of a file.
    #[clap(
        long = "system-prompt-file",
        value_name = "PATH",
        conflicts_with_all = ["system_prompt", "system_prompt_override"]
    )]
    pub system_prompt_file: Option<PathBuf>,
    /// Override the agent's system prompt.
    #[clap(
        long = "system-prompt-override",
        value_name = "PROMPT",
        conflicts_with_all = ["system_prompt", "system_prompt_file"]
    )]
    pub system_prompt_override: Option<String>,
    /// Resume a session by ID or title, the most recent if omitted, or the Nth most recent in this directory with `-N`.
    /// Non-ID values match session titles for the current directory, ignoring letter case; UUID-shaped values always mean IDs.
    /// Among duplicate titles a sole renamed match wins; otherwise the resume fails as ambiguous.
    #[arg(
        long = "resume",
        short = 'r',
        value_name = "SESSION_ID_OR_TITLE",
        num_args = 0..= 1,
        default_missing_value = "",
        allow_negative_numbers = true,
        conflicts_with_all = ["continue_last_session"]
    )]
    pub resume_session: Option<String>,
    /// Resume a previous session by session ID (alias for --resume).
    #[arg(
        long = "load",
        value_name = "SESSION_ID",
        hide = true,
        conflicts_with_all = ["continue_last_session"]
    )]
    pub load_session: Option<String>,
    /// Set by [`Self::pin_local_resume_target`]: the resume target was resolved (or definitively missed) before the OS sandbox.
    /// Materialization must therefore not re-run local title selection.
    #[clap(skip)]
    pub resume_target_pinned: bool,
    /// Sandbox profile of the title-pinned session, captured at pin time from the selected summary (outer `None` means no title pin happened).
    /// The id-based peek cannot re-derive it: a legacy id duplicated across cwd dirs makes that lookup ambiguous.
    #[clap(skip)]
    pub(crate) pinned_resume_profile: Option<Option<String>>,
    /// Continue the most recent session for the current working directory.
    #[arg(
        short = 'c',
        long = "continue",
        conflicts_with_all = ["resume_session",
        "load_session"]
    )]
    pub continue_last_session: bool,
    /// Use a specific session UUID for a **new** conversation (must be a valid UUID and must not already exist under the target session directory).
    /// With `--resume`/`--continue`, only valid together with `--fork` or `--fork-session` (names the forked session).
    /// Does not resume existing sessions, use `--resume` / `--continue` instead.
    #[arg(short = 's', long = "session-id", value_name = "SESSION_ID")]
    pub session_id: Option<String>,
    /// When resuming (`--resume` / `--continue`), create a new session ID instead of reusing the original (optionally set via `--session-id`).
    /// Without a session to resume, this starts a new session.
    #[arg(long = "fork-session", conflicts_with = "fork")]
    pub fork_session: bool,
    /// Copy an existing session into a new one and leave the original running.
    /// With `--resume` or `--continue`, that session is the source. Alone, the source is the most recent session in this directory.
    #[arg(long = "fork", conflicts_with = "fork_session")]
    pub fork: bool,
    /// Start the session in a new git worktree, optionally named.
    /// With `--resume` of a remote session, pass `--restore-code` to apply the snapshot codebase (conversation is restored either way).
    #[arg(short = 'w', long = "worktree", num_args = 0..= 1, default_missing_value = "")]
    pub worktree: Option<String>,
    /// Branch, tag, or commit to base the worktree on (with `--worktree`).
    /// Defaults to the current HEAD of the source checkout when omitted.
    #[arg(long = "worktree-ref", visible_alias = "ref", requires = "worktree")]
    pub worktree_ref: Option<String>,
    /// Restore the original session's repository snapshot when resuming.
    /// Remote sessions require `--worktree` (never checks out into the current directory).
    /// Without this flag, resume restores conversation only.
    #[arg(long = "restore-code", requires = "resume_session")]
    pub restore_code: bool,
    /// Disable plan mode.
    #[arg(long = "no-plan")]
    pub no_plan: bool,
    /// Own a local `workspace_server` (replaces remote sandbox). Requires `--chat`.
    ///
    /// Compiled only with `--features local-workspace` (not implied by `chat`).
    #[cfg(feature = "local-workspace")]
    #[arg(
        long = "local-workspace",
        num_args = 0..= 1,
        value_name = "CWD",
        conflicts_with = "local_workspace_attach",
        requires = "chat"
    )]
    pub local_workspace: Option<Option<PathBuf>>,
    /// Attach an existing local `workspace_server` by `server_id`, replacing the chat sandbox (ExistingWorkspace only). Requires `--chat`.
    #[cfg(feature = "local-workspace")]
    #[arg(
        long = "local-workspace-attach",
        value_name = "SERVER_ID",
        conflicts_with = "local_workspace",
        requires = "chat"
    )]
    pub local_workspace_attach: Option<String>,
    /// Cwd override for local-workspace attach/own. Requires `--chat`.
    #[cfg(feature = "local-workspace")]
    #[arg(long = "local-workspace-cwd", value_name = "PATH", requires = "chat")]
    pub local_workspace_cwd: Option<PathBuf>,
    /// Disable subagent spawning.
    #[arg(long = "no-subagents")]
    pub no_subagents: bool,
    /// Disable structured question prompts from the agent.
    #[arg(long = "no-ask-user", hide = true)]
    pub no_ask_user: bool,
    /// Legacy compatibility flag for enabling cross-session memory.
    #[arg(
        long = "experimental-memory",
        conflicts_with = "no_memory",
        hide = true
    )]
    pub experimental_memory: bool,
    /// Legacy compatibility flag for disabling cross-session memory.
    #[arg(
        long = "no-memory",
        conflicts_with = "experimental_memory",
        hide = true
    )]
    pub no_memory: bool,
    /// Run a memory flush after the headless turn (or instead of a prompt when resuming). Calls `x.ai/memory/flush` and waits for the flush LLM.
    /// resuming). Calls `x.ai/memory/flush` and waits for the flush LLM.
    /// Headless only: `/flush` as `-p` text is not a reliable flush trigger.
    #[arg(long = "memory-flush", hide = true)]
    pub memory_flush: bool,
    /// Agent name or definition file path.
    #[arg(long = "agent", value_name = "NAME")]
    pub agent: Option<String>,
    /// Inline subagent definitions as JSON.
    #[arg(long = "agents", value_name = "JSON")]
    pub agents_json: Option<String>,
    /// Built-in tools to allow (comma-separated, repeatable; the lists join)
    #[arg(long = "tools", value_name = "TOOLS", action = ArgAction::Append)]
    pub cli_tools: Vec<String>,
    /// Built-in tools to remove (comma-separated, repeatable; the lists join)
    #[arg(
        long = "disallowed-tools",
        value_name = "TOOLS",
        action = ArgAction::Append
    )]
    pub cli_disallowed_tools: Vec<String>,
    /// Maximum number of agent turns.
    #[arg(
        long = "max-turns",
        value_name = "N",
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    pub max_turns: Option<u32>,
    /// Permission mode.
    #[arg(
        long = "permission-mode",
        value_name = "MODE",
        value_parser = clap::builder::PossibleValuesParser::new(
            xai_grok_shell::agent::config::PermissionMode::VALID_VALUES
        )
    )]
    pub permission_mode_flag: Option<String>,
    /// Disable web search and web fetch tools.
    #[arg(long = "disable-web-search")]
    pub disable_web_search: bool,
    /// Exit as soon as the first agent turn ends, without waiting for pending background bash/monitor tasks or background subagents (headless only).
    /// Use this for fast scripts that only need the first turn's text.
    /// Does not wait for server-side auto-wake output or persistent monitors (those hit the timeout).
    #[arg(long = "no-wait-for-background", hide = true)]
    pub no_wait_for_background: bool,
    /// Max seconds to wait for background work after the first turn ends (headless only).
    /// Applies to bash/monitor `task_completed`, the follow-up turn a finished task starts, background subagents (`SubagentFinished`), and any still-running non-persistent work.
    /// Hitting the limit stops that wait and the run exits with an error.
    /// Persistent `monitor(persistent:true)` never completes and always waits the full timeout.
    #[arg(
        long = "background-wait-timeout",
        value_name = "SECS",
        default_value = "600",
        conflicts_with = "no_wait_for_background",
        hide = true,
        value_parser = clap::value_parser!(u64).range(1..)
    )]
    pub background_wait_timeout_secs: u64,
    /// Sandbox profile for filesystem and network access.
    #[arg(long, env = "GROK_SANDBOX", value_name = "PROFILE")]
    pub sandbox: Option<String>,
    /// Session storage mode: local or writeback.
    #[arg(long = "storage-mode", value_name = "MODE", hide = true)]
    pub storage_mode: Option<String>,
    /// Override the client identifier sent to the agent.
    #[arg(long = "client-identifier", value_name = "ID", hide = true)]
    pub client_identifier: Option<String>,
    /// Hunk tracker mode: agent_only, all_dirty, or off ("disabled" is an alias for off, which turns the hunk tracker off entirely).
    #[arg(long = "hunk-tracker-mode", value_name = "MODE", hide = true)]
    pub hunk_tracker_mode: Option<String>,
    /// Enable terminal support for the agent.
    #[arg(long = "terminal", hide = true)]
    pub terminal: bool,
    /// Enable client-side file reads.
    #[arg(long = "fs-read", hide = true)]
    pub fs_read: bool,
    /// Enable client-side file writes.
    #[arg(long = "fs-write", hide = true)]
    pub fs_write: bool,
    /// Disable automatic updates for this session.
    #[arg(long = "no-auto-update", hide = true)]
    pub no_auto_update: bool,
    /// Enable the runtime turn-end TodoGate for this session.
    /// Session-scoped (not persisted).
    /// Highest precedence: overrides remote `todo_gate_enabled` and the built-in default (which is `false`).
    #[arg(long = "todo-gate", hide = true)]
    pub todo_gate: bool,
    /// Set the installer field in config.toml.
    #[arg(long = "installer", value_name = "VALUE", hide = true)]
    pub installer: Option<String>,
    /// Run inline instead of using the terminal alternate screen.
    #[arg(long = "no-alt-screen")]
    pub no_alt_screen: bool,
    /// Experimental: scrollback-native rendering.
    /// Finalized blocks are printed into the terminal's native scrollback (use the terminal's own scroll / selection).
    /// Session-scoped only, does not write config.
    #[arg(long = "minimal")]
    pub minimal: bool,
    /// Open in the standard fullscreen TUI for this session, overriding a config `[ui] screen_mode = "minimal"` preference.
    /// Session-scoped only, does not write config.
    /// Fullscreen-vs-inline still follows the alt-screen policy (--no-alt-screen, [terminal] alt_screen, terminal auto-detection).
    #[arg(long = "fullscreen", conflicts_with = "minimal")]
    pub fullscreen: bool,
    /// Write sampling events to ~/.grok/logs/sampling.jsonl.
    #[arg(long = "log-sampling", env = "GROK_LOG_SAMPLING", hide = true)]
    pub log_sampling: bool,
    /// Show the login screen even when credentials are already available.
    #[arg(long = "force-login", hide = true)]
    pub force_login: bool,
    /// Accepted and unused. Sign-in still reads `XAI_API_KEY`, not this flag.
    #[arg(long = "api-key", value_name = "KEY", hide = true, global = true)]
    pub api_key: Option<String>,
    /// Accepted and unused. Sign-in still reads `GROK_AUTH`, not this flag.
    #[arg(long = "auth-token", value_name = "TOKEN", hide = true, global = true)]
    pub auth_token: Option<String>,
    /// Use OAuth when the welcome screen starts authentication.
    #[arg(long = "oauth")]
    pub oauth: bool,
    /// Connect to a shared leader process.
    #[arg(long, conflicts_with = "no_leader", hide = true)]
    pub leader: bool,
    /// Run standalone even when leader mode is configured.
    #[arg(long, conflicts_with = "leader", hide = true)]
    pub no_leader: bool,
    /// Initial prompt for the interactive session, e.g. `grok "fix the bug"` or `grok --worktree=feat "create this feature"`.
    #[arg(
        value_name = "PROMPT",
        conflicts_with_all = &["single",
        "prompt_json",
        "prompt_file"]
    )]
    pub prompt: Option<String>,
    /// Subcommand (e.g., `agent`).
    #[command(subcommand, next_display_order = 0)]
    pub command: Option<Command>,
}
/// Outcome of resolving the startup sandbox profile for a (possibly resumed) session. See [`PagerArgs::startup_sandbox_profile`].
#[derive(Debug, PartialEq, Eq)]
pub enum SandboxStartup {
    /// Apply this profile. `None` means fall through to config/`off`.
    Apply(Option<String>),
    /// Resume requested a profile that differs from the one the session was created with.
    /// Refused so resuming can't silently change the sandbox.
    Conflict { requested: String, saved: String },
}
/// How resume-selection flags resolve for sandbox profile lookup.
/// Derived from [`PagerArgs::session_startup_intent`]; new-with-id is not a resume.
#[derive(Debug, PartialEq, Eq)]
pub enum ResumeTarget {
    /// Resume (or fork-from) a specific session id.
    SessionId(String),
    /// Resume (or fork-from) the most recent session for the current directory.
    MostRecentForCwd,
    /// Not resuming an existing session (new auto or new-with-id).
    None,
}
fn anchor_to_launch_dir(path: PathBuf, launch_dir: Option<&std::path::Path>) -> PathBuf {
    if path.is_absolute() {
        strip_cur_dir(path)
    } else if let Some(launch_dir) = launch_dir {
        strip_cur_dir(launch_dir.join(path))
    } else {
        strip_cur_dir(path)
    }
}
/// Pull the words of `-p` / `--single` / `--print` out of the raw argv and put them back as one prompt.
/// Flags after `-p` stay flags. Words on either side of those flags join with spaces.
/// A bare `-p` becomes an empty prompt so the caller reads stdin.
fn rewrite_print_argv(argv: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    if argv.len() < 2 {
        return argv;
    }
    let has_print = argv.iter().skip(1).any(|tok| {
        tok.to_str().is_some_and(|s| {
            matches!(s, "-p" | "--single" | "--print")
                || s.starts_with("--single=")
                || s.starts_with("--print=")
        })
    });
    if !has_print {
        return argv;
    }
    let cmd = PagerArgs::cli_command();
    let mut out = Vec::with_capacity(argv.len());
    out.push(argv[0].clone());
    let mut inline = std::ffi::OsString::new();
    let mut words = Vec::new();
    let mut i = 1;
    while i < argv.len() {
        let tok = &argv[i];
        let text = tok.to_str().unwrap_or("");
        if let Some(rest) = text.strip_prefix("--single=").or_else(|| text.strip_prefix("--print="))
        {
            if !inline.is_empty() {
                inline.push(" ");
            }
            inline.push(rest);
            i += 1;
            continue;
        }
        if matches!(text, "-p" | "--single" | "--print") {
            i += 1;
            continue;
        }
        if text == "--" {
            words.extend(argv[i + 1..].iter().cloned());
            break;
        }
        if text.starts_with('-') && text != "-" {
            out.push(tok.clone());
            // `--model=grok-4` already holds its value. The next word is prompt text.
            if !text.contains('=')
                && print_flag_consumes_next(&cmd, text)
                && let Some(next) = argv.get(i + 1)
            {
                let next_text = next.to_str().unwrap_or("");
                let next_is_flag = next_text.starts_with('-') && next_text != "-" && next_text != "--";
                if !next_is_flag {
                    out.push(next.clone());
                    i += 2;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        words.push(tok.clone());
        i += 1;
    }
    let mut joined = inline;
    for word in &words {
        if !joined.is_empty() {
            joined.push(" ");
        }
        joined.push(word);
    }
    out.push(std::ffi::OsString::from("--single"));
    out.push(joined);
    out
}

/// A following token is this flag's value when the flag requires one, or when it accepts one and the token is not itself a flag.
fn print_flag_consumes_next(cmd: &clap::Command, token: &str) -> bool {
    let Some(arg) = print_flag_arg(cmd, token) else {
        return false;
    };
    if let Some(range) = arg.get_num_args() {
        return range.max_values() > 0;
    }
    matches!(
        arg.get_action(),
        clap::ArgAction::Set | clap::ArgAction::Append
    )
}

fn print_flag_arg<'a>(cmd: &'a clap::Command, token: &str) -> Option<&'a clap::Arg> {
    if let Some(name) = token.strip_prefix("--") {
        let name = name.split('=').next().unwrap_or(name);
        return cmd.get_arguments().find(|arg| {
            arg.get_long() == Some(name)
                || arg
                    .get_all_aliases()
                    .into_iter()
                    .flatten()
                    .any(|alias| alias == name)
        });
    }
    let rest = token.strip_prefix('-')?;
    if rest.len() != 1 {
        return None;
    }
    let short = rest.chars().next()?;
    cmd.get_arguments().find(|arg| arg.get_short() == Some(short))
}

/// `grok ls` is `grok sessions list`. The name stays out of `--help`.
/// A second bare word (`grok ls extra`) is left as a prompt.
/// `-n` and `--limit` still take the following value. Words after `--` are not rewritten.
fn rewrite_sessions_ls_argv(argv: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    if argv.len() < 2 {
        return argv;
    }
    let cmd = PagerArgs::cli_command();
    let mut i = 1usize;
    while i < argv.len() {
        let Some(text) = argv.get(i).and_then(|tok| tok.to_str()) else {
            return argv;
        };
        if text == "--" {
            return argv;
        }
        if is_cli_flag(text) {
            let takes = !text.contains('=') && print_flag_consumes_next(&cmd, text);
            i += 1;
            i = consume_flag_value(&argv, i, takes);
            continue;
        }
        if text != "ls" {
            return argv;
        }
        let ls_at = i;
        i += 1;
        while i < argv.len() {
            let Some(text) = argv.get(i).and_then(|tok| tok.to_str()) else {
                return argv;
            };
            if text == "--" {
                break;
            }
            if is_cli_flag(text) {
                let takes = !text.contains('=')
                    && (print_flag_consumes_next(&cmd, text)
                        || matches!(text, "-n" | "--limit"));
                i += 1;
                i = consume_flag_value(&argv, i, takes);
                continue;
            }
            return argv;
        }
        let mut out = Vec::with_capacity(argv.len() + 1);
        out.extend(argv.iter().take(ls_at).cloned());
        out.push(std::ffi::OsString::from("sessions"));
        out.push(std::ffi::OsString::from("list"));
        out.extend(argv.iter().skip(ls_at + 1).cloned());
        return out;
    }
    argv
}

fn is_cli_flag(text: &str) -> bool {
    text.starts_with('-') && text != "-" && text != "--"
}

/// `grok about` is `grok version` when that argv would parse as `version`.
/// The name stays out of `--help`. `grok help about` is not rewritten.
/// A flag or extra word `version` rejects leaves `about` as the prompt.
fn rewrite_about_argv(argv: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    let Some(at) = command_word_index(&argv) else {
        return argv;
    };
    let Some(word) = argv.get(at).and_then(|tok| tok.to_str()) else {
        return argv;
    };
    if word != "about" {
        return argv;
    }
    let mut replaced = argv.clone();
    if let Some(slot) = replaced.get_mut(at) {
        *slot = std::ffi::OsString::from("version");
    }
    match PagerArgs::cli_command().try_get_matches_from(&replaced) {
        Ok(_) => replaced,
        Err(err) if err.kind() == clap::error::ErrorKind::DisplayHelp => replaced,
        Err(_) => argv,
    }
}

/// Index of the first bare word, after top-level flags. `None` once `--` is reached.
fn command_word_index(argv: &[std::ffi::OsString]) -> Option<usize> {
    if argv.len() < 2 {
        return None;
    }
    let cmd = PagerArgs::cli_command();
    let mut i = 1usize;
    while i < argv.len() {
        let text = argv.get(i).and_then(|tok| tok.to_str())?;
        if text == "--" {
            return None;
        }
        if is_cli_flag(text) {
            let takes = !text.contains('=') && print_flag_consumes_next(&cmd, text);
            i += 1;
            i = consume_flag_value(argv, i, takes);
            continue;
        }
        return Some(i);
    }
    None
}

/// Advance past a flag's value when the next token is not itself a flag.
fn consume_flag_value(argv: &[std::ffi::OsString], i: usize, takes_value: bool) -> usize {
    if !takes_value {
        return i;
    }
    let Some(next) = argv.get(i).and_then(|tok| tok.to_str()) else {
        return if argv.get(i).is_some() { i + 1 } else { i };
    };
    if next == "--" || is_cli_flag(next) {
        i
    } else {
        i + 1
    }
}

/// Clap's wording for `grok -p --resume` plus other flags.
/// A missing `-p` value is reported as `--single`, and a `--continue` conflict
/// reprints a usage line that still shows the flags that cannot combine.
pub(crate) fn clearer_p_resume_error(
    argv: &[std::ffi::OsString],
    rendered: &str,
) -> Option<&'static str> {
    let owned: Vec<&str> = argv.iter().filter_map(|arg| arg.to_str()).collect();
    clearer_p_resume_error_str(&owned, rendered)
}

pub(crate) fn clearer_p_resume_error_str(argv: &[&str], rendered: &str) -> Option<&'static str> {
    let has_print = argv
        .iter()
        .any(|arg| matches!(*arg, "-p" | "--single" | "--print"));
    let has_resume = argv.iter().any(|arg| {
        *arg == "-r" || *arg == "--resume" || arg.starts_with("--resume=")
    });
    if !has_print || !has_resume {
        return None;
    }
    if rendered.contains("a value is required for '--single <PROMPT>'") {
        return Some(
            "-p needs a prompt before other flags. --resume is not the prompt: grok -p \"PROMPT\" --resume SESSION",
        );
    }
    if rendered.contains("cannot be used with '--continue'")
        || rendered.contains("cannot be used with '--resume")
    {
        return Some("--resume and --continue cannot be used together");
    }
    None
}

fn first_summary_line(text: &str) -> Option<String> {
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.to_string())
    }
}
/// Keep each top-level command and option description to the first line, so `--help` can show it beside the name.
fn shorten_top_level_summaries(cmd: clap::Command) -> clap::Command {
    let cmd = cmd.mut_args(|arg| {
        let help = arg.get_help().map(|text| text.to_string());
        let arg = match help.as_deref().and_then(first_summary_line) {
            Some(line) => arg.help(line),
            None => arg,
        };
        // `--help` otherwise prints the long form, which puts each option's text on the next line.
        if arg.get_long() == Some("help") {
            arg.action(ArgAction::HelpShort)
        } else {
            arg
        }
    });
    cmd.mut_subcommands(|sub| {
        let about = sub.get_about().map(|text| text.to_string());
        match about.as_deref().and_then(first_summary_line) {
            Some(line) => sub.about(line),
            None => sub,
        }
    })
}
/// `--system-prompt`: read a regular file, otherwise keep the value.
/// Returns the override text and a stderr warning, when one should be printed.
pub(crate) fn system_prompt_value_or_file(value: &str) -> (String, Option<String>) {
    let path = std::path::Path::new(value);
    let warn = |detail: &str| {
        format!(
            "warning: --system-prompt '{value}': {detail}; using the value as the prompt text"
        )
    };
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => match std::fs::read_to_string(path) {
            Ok(text) => (text, None),
            Err(err) => (value.to_string(), Some(warn(&err.to_string()))),
        },
        Ok(_) => (value.to_string(), Some(warn("not a regular file"))),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            if value.chars().any(std::path::is_separator) {
                (value.to_string(), Some(warn("no such file")))
            } else {
                (value.to_string(), None)
            }
        }
        Err(err) => (value.to_string(), Some(warn(&err.to_string()))),
    }
}
/// Join repeated `--tools` / `--disallowed-tools` occurrences into the comma-separated list consumers already parse.
fn join_repeated_csv(parts: &[String]) -> Option<String> {
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(","))
    }
}
fn strip_cur_dir(path: PathBuf) -> PathBuf {
    path.components()
        .filter(|component| !matches!(component, std::path::Component::CurDir))
        .collect()
}
impl PagerArgs {
    /// `--trust` or `--trust mcp` asked to save folder trust.
    pub fn trust_requested(&self) -> bool {
        self.trust.is_some()
    }
    /// `--tools` occurrences joined for [`crate::headless::parse_comma_list`].
    pub fn joined_cli_tools(&self) -> Option<String> {
        join_repeated_csv(&self.cli_tools)
    }
    /// `--disallowed-tools` occurrences joined for [`crate::headless::parse_comma_list`].
    pub fn joined_cli_disallowed_tools(&self) -> Option<String> {
        join_repeated_csv(&self.cli_disallowed_tools)
    }
    pub fn memory_enabled_override(&self) -> Option<bool> {
        if self.experimental_memory {
            Some(true)
        } else if self.no_memory {
            Some(false)
        } else {
            None
        }
    }
    /// `--system-prompt` (a regular file's contents, otherwise the value itself),
    /// literal `--system-prompt-override`, or the contents of `--system-prompt-file`.
    pub fn resolve_system_prompt_override(&self) -> anyhow::Result<Option<String>> {
        if let Some(value) = &self.system_prompt {
            let (text, warning) = system_prompt_value_or_file(value);
            if let Some(warning) = warning {
                eprintln!("{warning}");
            }
            return Ok(Some(text));
        }
        if let Some(text) = &self.system_prompt_override {
            return Ok(Some(text.clone()));
        }
        let Some(path) = self.system_prompt_file.as_ref() else {
            return Ok(None);
        };
        std::fs::read_to_string(path).map(Some).map_err(|err| {
            anyhow::anyhow!(
                "failed to read system prompt file {}: {err}",
                path.display()
            )
        })
    }
    /// Stderr for `--api-key` and `--auth-token`.
    ///
    /// Official 1.0.99 parses both flags and does not apply them. A value that
    /// is empty after trimming names that flag. Any other value adds one line
    /// that names both flags. `--version`, `doctor`, and `help` return before
    /// the pager prints this.
    pub fn credential_flag_notice(&self) -> String {
        fn blank(value: Option<&str>) -> bool {
            value.is_some_and(|text| text.trim().is_empty())
        }
        fn present(value: Option<&str>) -> bool {
            value.is_some_and(|text| !text.trim().is_empty())
        }
        let mut notice = String::new();
        if blank(self.api_key.as_deref()) {
            notice.push_str("grok: `--api-key` got an empty value, so it sets nothing\n");
        }
        if blank(self.auth_token.as_deref()) {
            notice.push_str("grok: `--auth-token` got an empty value, so it sets nothing\n");
        }
        if present(self.api_key.as_deref()) || present(self.auth_token.as_deref()) {
            notice.push_str(
                "grok: `--api-key` and `--auth-token` set nothing. This build has no sign-in that reads them.\n",
            );
        }
        notice
    }
    pub(crate) fn memory_override_flag(&self) -> Option<&'static str> {
        if self.experimental_memory {
            Some("--experimental-memory")
        } else if self.no_memory {
            Some("--no-memory")
        } else {
            None
        }
    }
    /// Parse CLI arguments without applying side effects.
    ///
    /// Uses `args_os` so a non-UTF-8 path does not panic before clap runs.
    /// A non-UTF-8 text value (`-p`) is clap's usage error instead.
    pub fn parse_cli() -> Self {
        match Self::try_parse_os(std::env::args_os()) {
            Ok(args) => args,
            Err(err) => {
                let argv: Vec<std::ffi::OsString> = std::env::args_os().collect();
                if let Some(line) = clearer_p_resume_error(&argv, &err.to_string()) {
                    eprintln!("error: {line}");
                    std::process::exit(err.exit_code());
                }
                err.exit()
            }
        }
    }
    fn try_parse_os<I>(argv: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = std::ffi::OsString>,
    {
        let mut argv = argv.into_iter();
        let bin_name = argv
            .next()
            .as_ref()
            .map(std::path::Path::new)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|n| matches!(*n, "grok" | "agent" | "gork"))
            .unwrap_or("grok")
            .to_owned();
        Self::try_parse_prepared(std::iter::once(std::ffi::OsString::from(bin_name)).chain(argv))
    }
    /// The command `parse_cli` uses. Top-level `--help` prints one-line summaries.
    pub(crate) fn cli_command() -> clap::Command {
        use clap::CommandFactory;
        shorten_top_level_summaries(<Self as CommandFactory>::command())
    }
    fn try_parse_prepared<I, T>(itr: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let argv: Vec<std::ffi::OsString> = itr.into_iter().map(Into::into).collect();
        let argv = rewrite_print_argv(argv);
        let argv = rewrite_sessions_ls_argv(argv);
        let argv = rewrite_about_argv(argv);
        let matches = Self::cli_command().try_get_matches_from(argv)?;
        <Self as clap::FromArgMatches>::from_arg_matches(&matches)
    }
    /// Help for `grok help [COMMAND...]`. An empty list is the top-level summary.
    pub fn render_subcommand_help(topics: &[String]) -> Result<String, String> {
        let mut cmd = Self::cli_command();
        for topic in topics {
            let Some(sub) = cmd.find_subcommand(topic).cloned() else {
                return Err(format!(
                    "error: unrecognized subcommand '{topic}'\n\n{}",
                    cmd.render_help()
                ));
            };
            cmd = sub;
        }
        Ok(cmd.render_help().to_string())
    }
    /// Apply launch-directory path anchoring and `--cwd` after early commands have been dispatched without filesystem or process initialization.
    pub fn apply_cwd(self) -> anyhow::Result<Self> {
        let launch_dir = std::env::current_dir().ok();
        self.apply_cwd_from(launch_dir.as_deref())
    }
    fn apply_cwd_from(mut self, launch_dir: Option<&std::path::Path>) -> anyhow::Result<Self> {
        if let Some(socket) = self.leader_socket.take() {
            self.leader_socket = Some(anchor_to_launch_dir(socket, launch_dir));
        }
        if let Some(file) = self.debug_file.take() {
            self.debug_file = Some(anchor_to_launch_dir(file, launch_dir));
        }
        if let Some(cwd) = self.cwd.take() {
            // Anchor before chdir. A later canonicalize of the same relative path would
            // otherwise join it onto the directory we just entered (`a/a`).
            let cwd = anchor_to_launch_dir(cwd, launch_dir);
            std::env::set_current_dir(&cwd).map_err(|e| {
                anyhow::anyhow!("Failed to set working directory to {:?}: {}", cwd, e)
            })?;
            self.cwd = Some(cwd);
        }
        Ok(self)
    }
    /// Optional-flag accessor; always `false` in builds without the optional feature, so call sites need no `cfg` of their own.
    pub fn chat(&self) -> bool {
        false
    }
    /// `--local-workspace[=cwd]` own-mode flag.
    #[cfg(feature = "local-workspace")]
    pub fn local_workspace(&self) -> Option<Option<&std::path::Path>> {
        self.local_workspace.as_ref().map(|inner| inner.as_deref())
    }
    /// `--local-workspace-attach=<server_id>`.
    #[cfg(feature = "local-workspace")]
    pub fn local_workspace_attach(&self) -> Option<&str> {
        self.local_workspace_attach.as_deref()
    }
    /// `--local-workspace-cwd=<path>`.
    #[cfg(feature = "local-workspace")]
    pub fn local_workspace_cwd(&self) -> Option<&std::path::Path> {
        self.local_workspace_cwd.as_deref()
    }
    /// Get the session ID to resume, from either --resume or --load (hidden alias).
    /// Returns `None` when `--resume` was omitted, empty, or `-1` (the most-recent sentinels).
    /// Use [`resume_most_recent`] to detect that case.
    pub fn session_to_resume(&self) -> Option<&str> {
        let (resume_id, _) = crate::app::session_startup::classify_resume_value(
            self.resume_session.as_deref(),
        );
        resume_id.or(self.load_session.as_deref().filter(|s| !s.is_empty()))
    }
    /// Whether `--resume` means the most recent session: no value, or `-1`.
    pub fn resume_most_recent(&self) -> bool {
        crate::app::session_startup::classify_resume_value(self.resume_session.as_deref()).1
    }
    pub(crate) fn local_resume_selection(
        &self,
    ) -> xai_grok_shell::session::persistence::RecentSessionSelection {
        use xai_grok_shell::session::unified_list::HeadlessPolicy;
        let policy = if self.single.is_some()
            || self.prompt_json.is_some()
            || self.prompt_file.is_some()
            || self.memory_flush
        {
            HeadlessPolicy::Include
        } else {
            HeadlessPolicy::Exclude
        };
        xai_grok_shell::session::persistence::RecentSessionSelection::from_headless_policy(policy)
    }
    /// Classify flags for sandbox profile lookup on an existing session.
    ///
    /// Uses [`Self::session_startup_intent`]; invalid combos fall through to `None` (caller should have rejected intent errors earlier at startup).
    pub fn resume_target(&self) -> ResumeTarget {
        use crate::app::session_startup::SessionStartupIntent;
        match self.session_startup_intent() {
            Ok(SessionStartupIntent::Resume {
                session_id: Some(id),
                ..
            })
            | Ok(SessionStartupIntent::ForkFrom {
                source_session_id: Some(id),
                ..
            }) => ResumeTarget::SessionId(id),
            Ok(SessionStartupIntent::Resume {
                most_recent_for_cwd: true,
                ..
            })
            | Ok(SessionStartupIntent::ForkFrom {
                most_recent_for_cwd: true,
                ..
            }) => ResumeTarget::MostRecentForCwd,
            _ => ResumeTarget::None,
        }
    }
    /// Resolve the sandbox profile to apply at startup, accounting for the profile the resumed session was created with.
    /// `saved` is the resumed session's persisted profile (read once via [`Self::saved_resume_profile`]).
    /// An explicit `--sandbox`/`GROK_SANDBOX` that differs from the saved profile is refused: changing a session's sandbox on resume would be unsafe.
    pub fn startup_sandbox_profile(&self, saved: Option<&str>) -> SandboxStartup {
        let explicit = self.sandbox.as_deref().filter(|s| !s.is_empty());
        Self::resolve_startup_sandbox(explicit, saved.map(String::from))
    }
    /// When the command line passes `--sandbox enabled`, rewrite it to `workspace`
    /// unless `global_sandbox_toml` defines that exact spelling as a profile.
    /// A value that arrived only through `GROK_SANDBOX` stays as written.
    /// An unreadable global file returns the stderr line and leaves the flag unchanged.
    pub fn rewrite_explicit_sandbox_enabled<I, T>(
        &mut self,
        argv: I,
        global_sandbox_toml: &Path,
    ) -> Result<(), String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let Some(flag) = self
            .sandbox
            .clone()
            .filter(|name| name.eq_ignore_ascii_case("enabled"))
        else {
            return Ok(());
        };
        if !Self::sandbox_set_on_command_line(argv) {
            return Ok(());
        }
        match xai_grok_sandbox::cli_sandbox_enabled_name(&flag, global_sandbox_toml) {
            Ok(Some(name)) => {
                self.sandbox = Some(name);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(error) => Err(xai_grok_sandbox::sandbox_config_failure_line(&error)),
        }
    }
    /// True when this argv set `--sandbox`, rather than leaving the field to `GROK_SANDBOX`.
    fn sandbox_set_on_command_line<I, T>(argv: I) -> bool
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut command = <Self as CommandFactory>::command();
        let Ok(matches) = command.try_get_matches_from(argv) else {
            return false;
        };
        matches.value_source("sandbox") == Some(clap::parser::ValueSource::CommandLine)
    }
    /// `resume_target_pinned` records the pin so materialization never re-runs local title selection.
    /// Re-selecting after the sandbox would race a concurrent rename/create.
    /// Listing failures and ambiguity are hard errors here, reported before the sandbox (fail closed).
    pub fn pin_local_resume_target(&mut self) -> anyhow::Result<()> {
        let cwd_buf = std::env::current_dir().ok();
        let cwd_str = cwd_buf.as_deref().map(|p| p.to_string_lossy());
        self.pin_local_resume_target_for_cwd(cwd_str.as_deref())
    }
    /// Same as [`Self::pin_local_resume_target`] with an explicit cwd, so tests never mutate the process cwd.
    pub fn pin_local_resume_target_for_cwd(&mut self, cwd: Option<&str>) -> anyhow::Result<()> {
        if self.chat() {
            return Ok(());
        }
        if let Some(raw) = self.resume_session.as_deref()
            && let Some(index) =
                crate::app::session_startup::parse_resume_recent_index(raw).filter(|index| *index > 1)
        {
            let cwd = cwd.ok_or_else(|| anyhow::anyhow!("Failed to get cwd"))?;
            let (id, profile) = crate::app::session_startup::nth_recent_cwd_session(
                cwd,
                index,
                self.local_resume_selection(),
            )?;
            self.resume_target_pinned = true;
            self.pinned_resume_profile = Some(profile);
            self.resume_session = Some(id);
            return Ok(());
        }
        let Some(target) = self.session_to_resume().map(str::to_owned) else {
            return Ok(());
        };
        use crate::app::session_title_resolve::{PinnedResumeTarget, presandbox_resume_target};
        let pinned = presandbox_resume_target(&target, cwd, self.local_resume_selection())?;
        self.resume_target_pinned = true;
        if let PinnedResumeTarget::Title {
            ref id,
            ref sandbox_profile,
        } = pinned
        {
            eprintln!("Resuming session {} (matched by title)", id);
            self.pinned_resume_profile = Some(sandbox_profile.clone());
        }
        let Some(id) = pinned.id() else {
            return Ok(());
        };
        if self
            .resume_session
            .as_deref()
            .is_some_and(|s| !s.is_empty())
        {
            self.resume_session = Some(id);
        } else if self.load_session.as_deref().is_some_and(|s| !s.is_empty()) {
            self.load_session = Some(id);
        }
        Ok(())
    }
    /// The sandbox profile persisted with the session being resumed, if any.
    /// Local, best-effort; `None` when not resuming or nothing is found.
    /// Read once for the profile resume resolution.
    pub fn saved_resume_profile(&self) -> Option<String> {
        let cwd_buf = std::env::current_dir().ok();
        let cwd_str = cwd_buf.as_deref().map(|p| p.to_string_lossy());
        self.saved_resume_profile_for_cwd(cwd_str.as_deref())
    }
    /// Same as [`Self::saved_resume_profile`] with an explicit cwd, so tests never mutate the process cwd.
    pub fn saved_resume_profile_for_cwd(&self, cwd: Option<&str>) -> Option<String> {
        if let Some(pinned) = &self.pinned_resume_profile {
            return pinned.clone();
        }
        match self.resume_target() {
            ResumeTarget::SessionId(id) => {
                xai_grok_shell::session::persistence::resumed_session_sandbox_profile(
                    Some(&id),
                    cwd,
                )
            }
            ResumeTarget::MostRecentForCwd => {
                xai_grok_shell::session::persistence::resolve_recent_session_sandbox_profile(
                    cwd,
                    self.local_resume_selection(),
                )
            }
            ResumeTarget::None => None,
        }
    }
    /// Pure resolution of the explicit flag against the resumed session's saved profile.
    /// Separated from disk access so it can be unit-tested.
    fn resolve_startup_sandbox(explicit: Option<&str>, saved: Option<String>) -> SandboxStartup {
        match (explicit, saved) {
            (Some(x), Some(s))
                if x.parse::<xai_grok_sandbox::ProfileName>().ok()
                    != s.parse::<xai_grok_sandbox::ProfileName>().ok() =>
            {
                SandboxStartup::Conflict {
                    requested: x.to_owned(),
                    saved: s,
                }
            }
            (Some(x), _) => SandboxStartup::Apply(Some(x.to_owned())),
            (None, saved) => SandboxStartup::Apply(saved),
        }
    }
    /// The initial interactive prompt from the positional argument, trimmed.
    /// Returns `None` when no positional prompt was given or it is only whitespace.
    /// This is the `grok "<prompt>"` launch form; the headless `-p`/`--single` path is handled separately.
    pub fn initial_prompt(&self) -> Option<&str> {
        self.prompt
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn install_version_is_update_dash_dash_version() {
        let install = PagerArgs::try_parse_from(["grok", "install", "1.0.97"]).expect("install");
        let update = PagerArgs::try_parse_from(["grok", "update", "--version", "1.0.97"])
            .expect("update --version");
        let install_req = install
            .command
            .as_ref()
            .and_then(Command::to_update_request)
            .expect("install is an update");
        let update_req = update
            .command
            .as_ref()
            .and_then(Command::to_update_request)
            .expect("update is an update");
        assert_eq!(install_req, update_req);
        assert_eq!(install_req.version.as_deref(), Some("1.0.97"));
        assert!(!install_req.check);
        assert!(!install_req.force_reinstall);

        let missing = PagerArgs::try_parse_from(["grok", "install"]).expect_err("version required");
        assert_eq!(missing.kind(), clap::error::ErrorKind::MissingRequiredArgument);
        assert_eq!(missing.exit_code(), 2);

        let extra = PagerArgs::try_parse_from(["grok", "install", "1.0.97", "more"])
            .expect_err("one version");
        assert_eq!(extra.exit_code(), 2);

        let help = PagerArgs::command()
            .find_subcommand("install")
            .expect("install subcommand")
            .clone()
            .render_long_help()
            .to_string();
        assert!(
            help.contains("update --version"),
            "install help names the update alias: {help}"
        );
    }
    #[cfg(unix)]
    #[test]
    fn non_utf8_cwd_is_accepted_and_non_utf8_prompt_is_a_usage_error() {
        use std::os::unix::ffi::OsStringExt;
        let bad = std::ffi::OsString::from_vec(b"caf\xff".to_vec());
        let argv0 = std::ffi::OsString::from_vec(b"/opt/caf\xff/grok-bin".to_vec());
        let parsed = PagerArgs::try_parse_os([
            argv0,
            std::ffi::OsString::from("--cwd"),
            bad.clone(),
        ])
        .expect("non-utf8 --cwd");
        assert_eq!(
            parsed.cwd.as_deref().map(std::path::Path::as_os_str),
            Some(bad.as_os_str())
        );
        let err = PagerArgs::try_parse_os([
            std::ffi::OsString::from("grok"),
            std::ffi::OsString::from("-p"),
            bad,
        ])
        .expect_err("non-utf8 -p");
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidUtf8);
        assert_eq!(err.exit_code(), 2);
    }
    #[test]
    fn worker_parses_start_stop_status_controller_and_old_name() {
        let start = PagerArgs::try_parse_from([
            "grok",
            "worker",
            "start",
            "--name",
            "box",
            "--dir",
            "/tmp/a",
            "--dir",
            "/tmp/b",
            "--max-agents",
            "2",
        ])
        .expect("worker start");
        let Some(Command::Worker(args)) = start.command else {
            panic!("expected worker");
        };
        let WorkerCommand::Start {
            name,
            dirs,
            max_agents,
            ..
        } = args.command
        else {
            panic!("expected start");
        };
        let payload = worker_start_payload(name, &dirs, max_agents);
        assert_eq!(payload.name.as_deref(), Some("box"));
        assert_eq!(payload.worker_dirs, vec!["/tmp/a", "/tmp/b"]);
        assert_eq!(payload.max_agents, Some(2));
        for (argv, label) in [
            (vec!["grok", "worker", "stop"], "stop"),
            (vec!["grok", "worker", "status"], "status"),
            (vec!["grok", "worker", "controller"], "controller"),
            (vec!["grok", "cursor-worker", "status"], "alias"),
        ] {
            assert!(
                PagerArgs::try_parse_from(argv).is_ok(),
                "{label} should parse"
            );
        }
    }
    #[test]
    fn allow_accepts_allowed_tools_alias() {
        let dashed = PagerArgs::try_parse_from([
            "grok",
            "--allowed-tools",
            "Bash(ls)",
            "--allowed-tools",
            "Read",
        ])
        .expect("--allowed-tools parses");
        assert_eq!(dashed.allow_rules, vec!["Bash(ls)", "Read"]);
        let camel = PagerArgs::try_parse_from(["grok", "--allowedTools", "Bash(ls),Read"])
            .expect("--allowedTools parses");
        assert_eq!(camel.allow_rules, vec!["Bash(ls)", "Read"]);
        let help = PagerArgs::command().render_help().to_string();
        assert!(
            help.contains("--allowed-tools"),
            "help must show the alias: {help}"
        );
    }
    #[test]
    fn repeated_flags_keep_last_value_and_join_tool_lists() {
        let args = PagerArgs::try_parse_prepared([
            "grok",
            "--debug",
            "--debug",
            "--always-approve",
            "--yolo",
            "--model",
            "first",
            "--model",
            "second",
            "--cwd",
            "/tmp/first",
            "--cwd",
            "/tmp/second",
            "--output-format",
            "json",
            "--output-format",
            "plain",
            "--reasoning-effort",
            "low",
            "--effort",
            "high",
            "--tools",
            "read",
            "--tools",
            "write",
            "--disallowed-tools",
            "web_search",
            "--disallowed-tools",
            "web_fetch",
            "--allow",
            "Bash(ls)",
            "--allow",
            "Read",
            "--add-dir",
            "/tmp/a",
            "--add-dir",
            "/tmp/b",
            "--image",
            "one.png",
            "--image",
            "two.png",
        ])
        .expect("repeated flags parse");
        assert!(args.debug);
        assert!(args.yolo);
        assert_eq!(args.model.as_deref(), Some("second"));
        assert_eq!(args.cwd.as_deref(), Some(Path::new("/tmp/second")));
        assert_eq!(args.output_format, OutputFormat::Plain);
        assert_eq!(args.reasoning_effort.as_deref(), Some("high"));
        assert_eq!(
            crate::headless::parse_comma_list(args.joined_cli_tools().as_deref()),
            Some(vec!["read".to_string(), "write".to_string()])
        );
        assert_eq!(
            crate::headless::parse_comma_list(args.joined_cli_disallowed_tools().as_deref()),
            Some(vec!["web_search".to_string(), "web_fetch".to_string()])
        );
        assert_eq!(args.allow_rules, vec!["Bash(ls)", "Read"]);
        assert_eq!(
            args.add_dir,
            vec![PathBuf::from("/tmp/a"), PathBuf::from("/tmp/b")]
        );
        assert_eq!(
            args.images,
            vec![PathBuf::from("one.png"), PathBuf::from("two.png")]
        );

        let joined = PagerArgs::try_parse_prepared([
            "grok",
            "--tools",
            "read,write",
            "--tools",
            "grep",
            "--disallowed-tools",
            "web_search,web_fetch",
            "--disallowed-tools",
            "grep",
        ])
        .expect("tool lists join");
        assert_eq!(
            crate::headless::parse_comma_list(joined.joined_cli_tools().as_deref()),
            Some(vec![
                "read".to_string(),
                "write".to_string(),
                "grep".to_string()
            ])
        );
        assert_eq!(
            crate::headless::parse_comma_list(joined.joined_cli_disallowed_tools().as_deref()),
            Some(vec![
                "web_search".to_string(),
                "web_fetch".to_string(),
                "grep".to_string()
            ])
        );

        let help = PagerArgs::cli_command().render_help().to_string();
        assert!(
            help.contains("Built-in tools to allow (comma-separated, repeatable; the lists join)"),
            "{help}"
        );
        assert!(
            help.contains("Built-in tools to remove (comma-separated, repeatable; the lists join)"),
            "{help}"
        );

        let repeated_json = PagerArgs::try_parse_prepared([
            "grok",
            "plugin",
            "marketplace",
            "list",
            "--json",
            "--json",
        ])
        .expect("repeated --json");
        let Some(Command::Plugin(plugin)) = &repeated_json.command else {
            panic!("expected plugin");
        };
        let crate::plugin_cmd::PluginCommand::Marketplace(marketplace) = &plugin.command else {
            panic!("expected marketplace");
        };
        let crate::plugin_cmd::MarketplaceCommand::List { json, format } = &marketplace.command
        else {
            panic!("expected list");
        };
        assert!(*json);
        assert_eq!(*format, crate::plugin_cmd::MarketplaceListFormat::Text);

        let last_format = PagerArgs::try_parse_prepared([
            "grok",
            "plugin",
            "marketplace",
            "list",
            "--format",
            "text",
            "--format",
            "json",
        ])
        .expect("last --format wins");
        let Some(Command::Plugin(plugin)) = &last_format.command else {
            panic!("expected plugin");
        };
        let crate::plugin_cmd::PluginCommand::Marketplace(marketplace) = &plugin.command else {
            panic!("expected marketplace");
        };
        let crate::plugin_cmd::MarketplaceCommand::List { json, format } = &marketplace.command
        else {
            panic!("expected list");
        };
        assert!(!*json);
        assert_eq!(*format, crate::plugin_cmd::MarketplaceListFormat::Json);

        let both = PagerArgs::try_parse_prepared([
            "grok",
            "plugin",
            "marketplace",
            "list",
            "--json",
            "--format",
            "json",
        ])
        .expect_err("json and format still conflict");
        assert_eq!(both.kind(), clap::error::ErrorKind::ArgumentConflict);

        let resume = PagerArgs::try_parse_prepared(["grok", "--resume", "sess", "--continue"])
            .expect_err("resume and continue still conflict");
        assert_eq!(resume.kind(), clap::error::ErrorKind::ArgumentConflict);

        let forced = PagerArgs::try_parse_prepared([
            "grok",
            "plugin",
            "marketplace",
            "add",
            "--force",
            "--force",
            "https://example.com/repo.git",
        ])
        .expect("repeated --force");
        let Some(Command::Plugin(plugin)) = &forced.command else {
            panic!("expected plugin");
        };
        let crate::plugin_cmd::PluginCommand::Marketplace(marketplace) = &plugin.command else {
            panic!("expected marketplace");
        };
        let crate::plugin_cmd::MarketplaceCommand::Add { force, .. } = &marketplace.command else {
            panic!("expected add");
        };
        assert!(*force);
    }
    #[test]
    fn grok_ls_is_sessions_list_and_stays_out_of_help() {
        let listed = PagerArgs::try_parse_prepared(["grok", "ls", "-n", "2"]).expect("grok ls -n 2");
        assert!(
            matches!(listed.command, Some(Command::Sessions(_))),
            "{listed:?}"
        );
        assert!(format!("{listed:?}").contains("limit: 2"), "{listed:?}");

        let rooted = PagerArgs::try_parse_prepared([
            "grok", "--debug", "--cwd", "/tmp", "ls", "--limit", "5",
        ])
        .expect("flags around ls");
        assert!(rooted.debug);
        assert_eq!(rooted.cwd.as_deref(), Some(std::path::Path::new("/tmp")));
        assert!(format!("{rooted:?}").contains("limit: 5"), "{rooted:?}");

        let help = PagerArgs::try_parse_prepared(["grok", "ls", "--help"]).unwrap_err();
        assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
        let help_text = help.to_string();
        assert!(
            help_text.contains("Usage: grok sessions list"),
            "{help_text}"
        );
        assert!(PagerArgs::cli_command().find_subcommand("ls").is_none());

        let topic = PagerArgs::try_parse_prepared(["grok", "help", "ls"]).expect("help parses");
        let Some(Command::Help { command }) = &topic.command else {
            panic!("expected help, got {topic:?}");
        };
        let missing = PagerArgs::render_subcommand_help(command).unwrap_err();
        assert!(
            missing.contains("unrecognized subcommand 'ls'"),
            "{missing}"
        );

        match PagerArgs::try_parse_prepared(["grok", "ls", "extra"]) {
            Ok(args) => assert!(
                !matches!(args.command, Some(Command::Sessions(_))),
                "ls extra is a prompt, got {args:?}"
            ),
            Err(err) => assert!(
                !err.to_string().contains("sessions list"),
                "ls extra must not rewrite: {err}"
            ),
        }

        let after_dd = PagerArgs::try_parse_prepared(["grok", "--", "ls"]).expect("prompt after --");
        assert!(
            !matches!(after_dd.command, Some(Command::Sessions(_))),
            "{after_dd:?}"
        );

        let sessions_ls = PagerArgs::try_parse_prepared(["grok", "sessions", "ls"]).unwrap_err();
        assert!(
            !sessions_ls.to_string().contains("Usage: grok sessions list\n"),
            "{sessions_ls}"
        );
    }
    #[test]
    fn about_parses_as_version_when_version_would_accept_the_argv() {
        let plain = PagerArgs::try_parse_prepared(["grok", "about"]).expect("grok about");
        assert!(matches!(
            plain.command,
            Some(Command::Version { json: false })
        ));
        let json = PagerArgs::try_parse_prepared(["grok", "about", "--json"]).expect("about --json");
        assert!(matches!(json.command, Some(Command::Version { json: true })));
        let early = PagerArgs::try_parse_prepared(["grok", "--cwd", "/tmp", "about"])
            .expect("cwd before about");
        assert!(matches!(
            early.command,
            Some(Command::Version { json: false })
        ));
        assert_eq!(early.cwd.as_deref(), Some(std::path::Path::new("/tmp")));
        let sock = PagerArgs::try_parse_prepared([
            "grok",
            "about",
            "--leader-socket",
            "/tmp/leader.sock",
        ])
        .expect("about leader socket");
        assert!(matches!(
            sock.command,
            Some(Command::Version { json: false })
        ));
        assert_eq!(
            sock.leader_socket.as_deref(),
            Some(std::path::Path::new("/tmp/leader.sock"))
        );

        let help = PagerArgs::try_parse_prepared(["grok", "about", "--help"]).unwrap_err();
        assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
        let help_text = help.to_string();
        assert!(
            help_text.contains("Usage: grok version"),
            "{help_text}"
        );
        assert!(PagerArgs::cli_command().find_subcommand("about").is_none());

        let topic = PagerArgs::try_parse_prepared(["grok", "help", "about"]).expect("help parses");
        let Some(Command::Help { command }) = &topic.command else {
            panic!("expected help, got {topic:?}");
        };
        let missing = PagerArgs::render_subcommand_help(command).unwrap_err();
        assert!(
            missing.contains("unrecognized subcommand 'about'"),
            "{missing}"
        );

        let prompt = PagerArgs::try_parse_prepared(["grok", "about", "--cwd", "/tmp"])
            .expect("about --cwd stays a prompt");
        assert!(prompt.command.is_none(), "{prompt:?}");
        assert_eq!(prompt.prompt.as_deref(), Some("about"));
        assert_eq!(prompt.cwd.as_deref(), Some(std::path::Path::new("/tmp")));

        let format = PagerArgs::try_parse_prepared(["grok", "about", "--format", "json"]).unwrap_err();
        let format_text = format.to_string();
        assert!(
            format_text.contains("unexpected argument '--format'"),
            "{format_text}"
        );
        assert!(
            !format_text.contains("Usage: grok version"),
            "{format_text}"
        );

        match PagerArgs::try_parse_prepared(["grok", "about", "extra"]) {
            Ok(args) => assert!(
                !matches!(args.command, Some(Command::Version { .. })),
                "about extra is a prompt, got {args:?}"
            ),
            Err(err) => assert!(
                !err.to_string().contains("Usage: grok version"),
                "about extra must not rewrite: {err}"
            ),
        }
    }
    #[test]
    fn api_key_and_auth_token_flags_set_nothing() {
        let help = PagerArgs::try_parse_prepared(["grok", "--help"]).unwrap_err();
        assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
        let help_text = help.to_string();
        assert!(!help_text.contains("--api-key"), "{help_text}");
        assert!(!help_text.contains("--auth-token"), "{help_text}");

        let missing_key = PagerArgs::try_parse_prepared(["grok", "--api-key"]).unwrap_err();
        let missing_key_text = missing_key.to_string();
        assert!(
            missing_key_text.contains("a value is required for '--api-key <KEY>'"),
            "{missing_key_text}"
        );
        let missing_token = PagerArgs::try_parse_prepared(["grok", "--auth-token"]).unwrap_err();
        let missing_token_text = missing_token.to_string();
        assert!(
            missing_token_text.contains("a value is required for '--auth-token <TOKEN>'"),
            "{missing_token_text}"
        );

        let version = PagerArgs::try_parse_prepared([
            "grok",
            "version",
            "--api-key",
            "one",
            "--api-key",
            "local-probe-key",
        ])
        .expect("version keeps the last --api-key");
        assert!(matches!(version.command, Some(Command::Version { json: false })));
        assert_eq!(version.api_key.as_deref(), Some("local-probe-key"));
        assert_eq!(
            version.credential_flag_notice(),
            "grok: `--api-key` and `--auth-token` set nothing. This build has no sign-in that reads them.\n"
        );

        let about = PagerArgs::try_parse_prepared(["grok", "about", "--api-key", "local-probe-key"])
            .expect("about --api-key is version");
        assert!(matches!(about.command, Some(Command::Version { json: false })));
        assert_eq!(
            about.credential_flag_notice(),
            version.credential_flag_notice()
        );

        let both_blank = PagerArgs::try_parse_prepared([
            "grok",
            "--api-key",
            " ",
            "--auth-token",
            "\t",
            "version",
        ])
        .expect("whitespace values parse");
        assert_eq!(
            both_blank.credential_flag_notice(),
            "grok: `--api-key` got an empty value, so it sets nothing\n\
             grok: `--auth-token` got an empty value, so it sets nothing\n"
        );

        let key_blank = PagerArgs::try_parse_prepared([
            "grok",
            "--api-key",
            "",
            "--auth-token",
            "local-probe-token",
            "version",
        ])
        .expect("empty --api-key parses");
        assert_eq!(
            key_blank.credential_flag_notice(),
            "grok: `--api-key` got an empty value, so it sets nothing\n\
             grok: `--api-key` and `--auth-token` set nothing. This build has no sign-in that reads them.\n"
        );

        let token_blank =
            PagerArgs::try_parse_prepared(["grok", "--api-key=local-probe-key", "--auth-token", ""])
                .expect("equals form parses");
        assert_eq!(
            token_blank.credential_flag_notice(),
            "grok: `--auth-token` got an empty value, so it sets nothing\n\
             grok: `--api-key` and `--auth-token` set nothing. This build has no sign-in that reads them.\n"
        );

        let early = PagerArgs::try_parse_prepared(["grok", "-v", "--api-key", "local-probe-key"])
            .expect("-v still parses the flag");
        assert!(early.version);
        assert!(!early.credential_flag_notice().is_empty());
    }
    #[test]
    fn help_gives_each_command_and_option_a_one_line_summary() {
        let err = PagerArgs::try_parse_prepared(["grok", "--help"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
        let help = err.to_string();
        let cmd = PagerArgs::cli_command().term_width(200);
        let rendered = cmd.clone().render_help().to_string();
        for sub in cmd.get_subcommands().filter(|sub| !sub.is_hide_set()) {
            let name = sub.get_name();
            let about = sub
                .get_about()
                .map(|text| text.to_string())
                .unwrap_or_default();
            assert!(
                !about.is_empty() && !about.contains('\n'),
                "{name} needs a one-line summary, got {about:?}"
            );
            assert!(
                rendered
                    .lines()
                    .any(|line| line.contains(name) && line.contains(about.as_str())),
                "{name} summary is not on one line in:\n{rendered}"
            );
            assert!(
                help.contains(about.as_str()),
                "--help should include the {name} summary"
            );
        }
        for arg in cmd.get_arguments().filter(|arg| !arg.is_hide_set()) {
            let Some(flag) = arg
                .get_long()
                .map(|name| format!("--{name}"))
                .or_else(|| arg.get_short().map(|name| format!("-{name}")))
            else {
                continue;
            };
            let summary = arg
                .get_help()
                .map(|text| text.to_string())
                .unwrap_or_default();
            assert!(
                !summary.is_empty() && !summary.contains('\n'),
                "{flag} needs a one-line summary, got {summary:?}"
            );
            assert!(
                rendered
                    .lines()
                    .any(|line| line.contains(&flag) && line.contains(summary.as_str())),
                "{flag} summary is not on one line in:\n{rendered}"
            );
        }
    }
    #[test]
    fn help_command_dash_h_and_dash_dash_help_print_its_own_help() {
        for flag in ["-h", "--help"] {
            let err = PagerArgs::try_parse_prepared(["grok", "help", flag]).unwrap_err();
            assert_eq!(
                err.kind(),
                clap::error::ErrorKind::DisplayHelp,
                "{flag} should print help, got {err}"
            );
            let text = err.to_string();
            assert!(
                text.contains("Print this message or the help of the given subcommand(s)"),
                "{flag} should describe the help command, got {text}"
            );
            assert!(
                text.contains("Print help for the subcommand(s)"),
                "{flag} should describe the help command's argument, got {text}"
            );
            assert!(
                !text.to_lowercase().contains("unexpected"),
                "{flag} must not be an error, got {text}"
            );
        }
        let args = PagerArgs::try_parse_prepared(["grok", "help", "doctor"]).expect("grok help doctor");
        assert!(matches!(
            args.command,
            Some(Command::Help { command }) if command == ["doctor"]
        ));
        let doctor = PagerArgs::render_subcommand_help(&["doctor".to_string()])
            .expect("doctor help renders");
        assert!(
            doctor.contains("Check terminal, clipboard, color, and input support"),
            "grok help doctor should show that command's summary, got {doctor}"
        );
    }
    #[test]
    fn gork_alias_parses_the_same_cli_and_names_itself() {
        let grok = PagerArgs::try_parse_os([
            std::ffi::OsString::from("/usr/local/bin/grok"),
            std::ffi::OsString::from("--version"),
        ])
        .expect("grok --version");
        let gork = PagerArgs::try_parse_os([
            std::ffi::OsString::from("/home/u/.grok/bin/gork"),
            std::ffi::OsString::from("--version"),
        ])
        .expect("gork --version");
        assert!(grok.version && gork.version);
        assert!(grok.command.is_none() && gork.command.is_none());

        let err = PagerArgs::try_parse_os([
            std::ffi::OsString::from("gork"),
            std::ffi::OsString::from("--not-a-real-flag"),
        ])
        .expect_err("unknown flag");
        let text = err.to_string();
        assert!(
            text.contains("Usage: gork"),
            "gork usage must name the alias: {text}"
        );

        let other = PagerArgs::try_parse_os([
            std::ffi::OsString::from("not-grok"),
            std::ffi::OsString::from("--not-a-real-flag"),
        ])
        .expect_err("unknown flag");
        let other_text = other.to_string();
        assert!(
            other_text.contains("Usage: grok"),
            "an unrecognized argv0 still parses as grok: {other_text}"
        );
    }
    #[test]
    fn version_flags_parse_as_early_intent_without_exiting() {
        for flag in ["--version", "-v", "-V"] {
            let args = PagerArgs::try_parse_from(["grok", flag]).expect("version flag parses");
            assert!(args.version, "{flag} must set the early version intent");
            assert!(args.command.is_none());
        }
    }
    #[test]
    fn ordinary_and_doctor_parsing_do_not_set_version_intent() {
        assert!(!PagerArgs::try_parse_from(["grok"]).unwrap().version);
        assert!(
            !PagerArgs::try_parse_from(["grok", "doctor"])
                .unwrap()
                .version
        );
        assert!(matches!(
            PagerArgs::try_parse_from(["grok", "version"])
                .unwrap()
                .command,
            Some(Command::Version { json: false })
        ));
    }
    #[test]
    fn doctor_accepts_report_and_explicit_fix_forms() {
        let bare = PagerArgs::try_parse_from(["grok", "doctor"]).expect("bare doctor parses");
        assert!(matches!(
            bare.command,
            Some(Command::Doctor(crate::doctor_cmd::DoctorArgs {
                json: false,
                command: None,
            }))
        ));
        let json =
            PagerArgs::try_parse_from(["grok", "doctor", "--json"]).expect("doctor --json parses");
        assert!(matches!(
            json.command,
            Some(Command::Doctor(crate::doctor_cmd::DoctorArgs {
                json: true,
                command: None,
            }))
        ));
        for id in [
            "terminal.ssh-wrap",
            "tmux-clipboard",
            "terminal.dcs-passthrough",
            "tmux-extended-keys",
        ] {
            let fix = PagerArgs::try_parse_from(["grok", "doctor", "fix", id, "--yes"])
                .expect("doctor fix parses");
            assert!(matches!(
                fix.command,
                Some(Command::Doctor(crate::doctor_cmd::DoctorArgs {
                    json: false,
                    command: Some(crate::doctor_cmd::DoctorCommand::Fix(
                        crate::doctor_cmd::FixArgs { id: Some(ref parsed), yes: true }
                    )),
                })) if parsed == id
            ));
        }
        let list = PagerArgs::try_parse_from(["grok", "doctor", "fix"])
            .expect("doctor fix without an ID lists applicable fixes");
        assert!(matches!(
            list.command,
            Some(Command::Doctor(crate::doctor_cmd::DoctorArgs {
                json: false,
                command: Some(crate::doctor_cmd::DoctorCommand::Fix(
                    crate::doctor_cmd::FixArgs {
                        id: None,
                        yes: false
                    }
                )),
            }))
        ));
        for unsupported in [
            vec!["grok", "doctor", "all"],
            vec!["grok", "doctor", "fix", "ssh-wrap", "extra"],
            vec!["grok", "doctor", "fix", "--yes"],
            vec!["grok", "doctor", "--json", "fix", "terminal.ssh-wrap"],
        ] {
            let error = PagerArgs::try_parse_from(unsupported)
                .expect_err("unsupported doctor form must fail");
            assert_eq!(error.exit_code(), 2);
        }
    }
    #[test]
    fn resume_target_classifies_flags() {
        assert_eq!(
            PagerArgs::try_parse_from(["grok"]).unwrap().resume_target(),
            ResumeTarget::None
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "-c"])
                .unwrap()
                .resume_target(),
            ResumeTarget::MostRecentForCwd
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "--resume"])
                .unwrap()
                .resume_target(),
            ResumeTarget::MostRecentForCwd
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "--resume", "sess-1"])
                .unwrap()
                .resume_target(),
            ResumeTarget::SessionId("sess-1".to_string())
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "-s", "sess-2"])
                .unwrap()
                .resume_target(),
            ResumeTarget::None
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "-r", "old", "--fork-session"])
                .unwrap()
                .resume_target(),
            ResumeTarget::SessionId("old".to_string())
        );
    }
    /// The screen-mode flags are mutually exclusive.
    /// The pair exists so one can override the other's sticky config value; accepting both in one invocation would be ambiguous.
    #[test]
    fn minimal_and_fullscreen_flags_conflict() {
        let args = PagerArgs::try_parse_from(["grok", "--minimal"]).unwrap();
        assert!(args.minimal && !args.fullscreen);
        let args = PagerArgs::try_parse_from(["grok", "--fullscreen"]).unwrap();
        assert!(args.fullscreen && !args.minimal);
        let err = PagerArgs::try_parse_from(["grok", "--minimal", "--fullscreen"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }
    #[test]
    fn agent_plugin_dir_repeatable_and_canonicalized() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        let file = tmp.path().join("file.txt");
        std::fs::write(&file, "x").unwrap();
        let missing = tmp.path().join("missing");
        let args = PagerArgs::try_parse_from([
            "grok".as_ref(),
            "agent".as_ref(),
            "--no-leader".as_ref(),
            "--plugin-dir".as_ref(),
            dir.as_os_str(),
            "--plugin-dir".as_ref(),
            file.as_os_str(),
            "--plugin-dir".as_ref(),
            missing.as_os_str(),
            "stdio".as_ref(),
        ])
        .unwrap();
        let Some(Command::Agent(agent)) = args.command else {
            panic!("expected agent subcommand");
        };
        assert_eq!(agent.plugin_dirs, vec![dir.clone(), file, missing]);
        assert!(matches!(agent.mode, Some(AgentCmd::Stdio)));
        assert!(agent.no_leader);
        assert_eq!(
            agent.canonical_plugin_dirs(),
            vec![dunce::canonicalize(&dir).unwrap()]
        );
    }
    #[test]
    fn resolve_startup_sandbox_cases() {
        use SandboxStartup::{Apply, Conflict};
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("strict"), None),
            Apply(Some("strict".to_string()))
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("workspace"), Some("workspace".to_string())),
            Apply(Some("workspace".to_string()))
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("read-only"), Some("workspace".to_string())),
            Conflict {
                requested: "read-only".to_string(),
                saved: "workspace".to_string(),
            }
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(None, Some("workspace".to_string())),
            Apply(Some("workspace".to_string()))
        );
        assert_eq!(PagerArgs::resolve_startup_sandbox(None, None), Apply(None));
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("readonly"), Some("read-only".to_string())),
            Apply(Some("readonly".to_string()))
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("none"), Some("off".to_string())),
            Apply(Some("none".to_string()))
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("enabled"), Some("workspace".to_string())),
            Conflict {
                requested: "enabled".to_string(),
                saved: "workspace".to_string(),
            }
        );
        assert_eq!(
            PagerArgs::resolve_startup_sandbox(Some("enabled"), Some("enabled".to_string())),
            Apply(Some("enabled".to_string()))
        );
    }
    #[test]
    fn explicit_sandbox_enabled_rewrites_before_resume_compare() {
        let root = tempfile::tempdir().unwrap();
        let global = root.path().join("sandbox.toml");
        let project = root.path().join(".grok").join("sandbox.toml");
        std::fs::create_dir_all(project.parent().unwrap()).unwrap();
        std::fs::write(&project, "[profiles.enabled]\nextends = \"strict\"\n").unwrap();

        let argv = ["grok", "--sandbox", "enabled"];
        let mut args = PagerArgs::try_parse_from(argv).unwrap();
        args.rewrite_explicit_sandbox_enabled(argv, &global).unwrap();
        assert_eq!(args.sandbox.as_deref(), Some("workspace"));
        assert_eq!(
            args.startup_sandbox_profile(Some("workspace")),
            SandboxStartup::Apply(Some("workspace".to_string()))
        );
        assert_eq!(
            args.startup_sandbox_profile(Some("enabled")),
            SandboxStartup::Conflict {
                requested: "workspace".to_string(),
                saved: "enabled".to_string(),
            }
        );

        // Clap stores GROK_SANDBOX in the same field. Without the flag, that value stays.
        let mut from_env = PagerArgs::try_parse_from(["grok"]).unwrap();
        from_env.sandbox = Some("enabled".to_string());
        from_env
            .rewrite_explicit_sandbox_enabled(["grok"], &global)
            .unwrap();
        assert_eq!(from_env.sandbox.as_deref(), Some("enabled"));

        std::fs::write(&global, "[profiles.enabled]\nextends = \"workspace\"\n").unwrap();
        let custom_argv = ["grok", "--sandbox", "enabled"];
        let mut custom = PagerArgs::try_parse_from(custom_argv).unwrap();
        custom
            .rewrite_explicit_sandbox_enabled(custom_argv, &global)
            .unwrap();
        assert_eq!(custom.sandbox.as_deref(), Some("enabled"));
        assert_eq!(
            custom.startup_sandbox_profile(Some("workspace")),
            SandboxStartup::Conflict {
                requested: "enabled".to_string(),
                saved: "workspace".to_string(),
            }
        );
        assert_eq!(
            custom.startup_sandbox_profile(Some("enabled")),
            SandboxStartup::Apply(Some("enabled".to_string()))
        );

        let spelled_argv = ["grok", "--sandbox=ENABLED"];
        let mut spelled = PagerArgs::try_parse_from(spelled_argv).unwrap();
        spelled
            .rewrite_explicit_sandbox_enabled(spelled_argv, &global)
            .unwrap();
        assert_eq!(spelled.sandbox.as_deref(), Some("workspace"));

        std::fs::write(&global, "[profiles.ENABLED]\n").unwrap();
        let exact_argv = ["grok", "--sandbox", "ENABLED"];
        let mut exact = PagerArgs::try_parse_from(exact_argv).unwrap();
        exact
            .rewrite_explicit_sandbox_enabled(exact_argv, &global)
            .unwrap();
        assert_eq!(exact.sandbox.as_deref(), Some("ENABLED"));

        std::fs::write(&global, "not = [[[toml").unwrap();
        let broken_argv = ["grok", "--sandbox", "enabled"];
        let mut broken = PagerArgs::try_parse_from(broken_argv).unwrap();
        let line = broken
            .rewrite_explicit_sandbox_enabled(broken_argv, &global)
            .unwrap_err();
        assert_eq!(broken.sandbox.as_deref(), Some("enabled"));
        assert!(line.starts_with("error: sandbox profile settings in "));
        assert!(line.contains(&global.display().to_string()));
        assert!(line.contains("could not be read:"));

        let other_argv = ["grok", "--sandbox", "disabled"];
        let mut other = PagerArgs::try_parse_from(other_argv).unwrap();
        let unread = root.path().join("dir-toml");
        std::fs::create_dir(&unread).unwrap();
        other
            .rewrite_explicit_sandbox_enabled(other_argv, &unread)
            .unwrap();
        assert_eq!(other.sandbox.as_deref(), Some("disabled"));
    }
    #[test]
    fn startup_sandbox_profile_no_resume() {
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "--sandbox", "strict"])
                .unwrap()
                .startup_sandbox_profile(None),
            SandboxStartup::Apply(Some("strict".to_string()))
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok", "--sandbox", ""])
                .unwrap()
                .startup_sandbox_profile(None),
            SandboxStartup::Apply(None)
        );
        assert_eq!(
            PagerArgs::try_parse_from(["grok"])
                .unwrap()
                .startup_sandbox_profile(None),
            SandboxStartup::Apply(None)
        );
    }
    #[test]
    fn relative_cwd_is_the_launch_child_not_a_nested_copy() {
        let launch = tempfile::tempdir().unwrap();
        let child = launch.path().join("a");
        std::fs::create_dir(&child).unwrap();
        let previous = std::env::current_dir().unwrap();
        struct RestoreCwd(std::path::PathBuf);
        impl Drop for RestoreCwd {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _restore = RestoreCwd(previous);
        let args = PagerArgs::try_parse_from(["grok", "--cwd", "a"])
            .unwrap()
            .apply_cwd_from(Some(launch.path()))
            .unwrap();
        assert_eq!(args.cwd.as_deref(), Some(child.as_path()));
        assert_eq!(std::env::current_dir().unwrap(), child);
        assert_ne!(std::env::current_dir().unwrap(), child.join("a"));
    }
    #[test]
    fn launch_directory_anchoring_precedes_cwd_change() {
        let args = PagerArgs::try_parse_from([
            "grok",
            "--leader-socket",
            "relative.sock",
            "--debug-file",
            "relative.log",
        ])
        .unwrap()
        .apply_cwd_from(Some(std::path::Path::new("/launch")))
        .unwrap();
        assert_eq!(
            args.leader_socket.as_deref(),
            Some(std::path::Path::new("/launch/relative.sock"))
        );
        assert_eq!(
            args.debug_file.as_deref(),
            Some(std::path::Path::new("/launch/relative.log"))
        );
    }
    #[test]
    fn launch_directory_anchoring_normalizes_dot_components() {
        for (input, expected) in [
            ("./leader.sock", "/launch/leader.sock"),
            ("logs/../debug.log", "/launch/logs/../debug.log"),
            ("../leader.sock", "/launch/../leader.sock"),
        ] {
            assert_eq!(
                anchor_to_launch_dir(PathBuf::from(input), Some(std::path::Path::new("/launch"))),
                PathBuf::from(expected),
                "input: {input}"
            );
        }
    }
    #[test]
    fn leader_socket_flag_parses_at_root() {
        let args = PagerArgs::try_parse_from(["grok", "--leader-socket", "/tmp/leader-x.sock"])
            .expect("--leader-socket parses at the root");
        assert_eq!(
            args.leader_socket.as_deref(),
            Some(std::path::Path::new("/tmp/leader-x.sock"))
        );
    }
    #[test]
    fn leader_socket_flag_is_global_for_subcommands() {
        let args = PagerArgs::try_parse_from([
            "grok",
            "agent",
            "leader",
            "--leader-socket",
            "/tmp/leader-y.sock",
        ])
        .expect("--leader-socket parses after a subcommand (global)");
        assert_eq!(
            args.leader_socket.as_deref(),
            Some(std::path::Path::new("/tmp/leader-y.sock"))
        );
    }
    #[test]
    fn leader_socket_flag_defaults_to_none() {
        let args = PagerArgs::try_parse_from(["grok"]).expect("bare grok parses");
        assert!(args.leader_socket.is_none());
    }
    #[test]
    fn leader_mgmt_list_info_kill_parse() {
        let list = PagerArgs::try_parse_from(["grok", "leader", "list", "--json"])
            .expect("grok leader list --json");
        assert!(matches!(
            list.command,
            Some(Command::Leader(LeaderMgmtArgs {
                command: LeaderMgmtCommand::List { json: true },
            }))
        ));
        let info = PagerArgs::try_parse_from(["grok", "leader", "info", "--pid", "42"])
            .expect("grok leader info --pid");
        assert!(matches!(
            info.command,
            Some(Command::Leader(LeaderMgmtArgs {
                command: LeaderMgmtCommand::Info {
                    target: LeaderTargetArgs { pid: Some(42) },
                    json: false,
                },
            }))
        ));
        let kill = PagerArgs::try_parse_from(["grok", "leader", "kill"]).expect("grok leader kill");
        assert!(matches!(
            kill.command,
            Some(Command::Leader(LeaderMgmtArgs {
                command: LeaderMgmtCommand::Kill,
            }))
        ));
        assert!(PagerArgs::try_parse_from(["grok", "leader", "profile"]).is_err());
    }
    #[test]
    fn debug_file_flag_parses_and_is_global() {
        let root = PagerArgs::try_parse_from(["grok", "--debug-file", "/tmp/fire.txt"])
            .expect("--debug-file parses at the root");
        assert_eq!(
            root.debug_file.as_deref(),
            Some(std::path::Path::new("/tmp/fire.txt"))
        );
        let sub =
            PagerArgs::try_parse_from(["grok", "agent", "stdio", "--debug-file", "/tmp/f.txt"])
                .expect("--debug-file parses after a subcommand (global)");
        assert_eq!(
            sub.debug_file.as_deref(),
            Some(std::path::Path::new("/tmp/f.txt"))
        );
    }
    #[test]
    fn debug_file_flag_defaults_to_none() {
        let args = PagerArgs::try_parse_from(["grok"]).expect("bare grok parses");
        assert!(args.debug_file.is_none());
    }
    #[test]
    fn positional_prompt_seeds_interactive_session() {
        let args =
            PagerArgs::try_parse_from(["grok", "fix the bug"]).expect("positional prompt parses");
        assert_eq!(args.initial_prompt(), Some("fix the bug"));
        assert!(args.command.is_none());
        assert!(args.single.is_none());
    }
    #[test]
    fn bare_grok_has_no_initial_prompt() {
        let args = PagerArgs::try_parse_from(["grok"]).expect("bare grok parses");
        assert_eq!(args.initial_prompt(), None);
    }
    #[test]
    fn initial_prompt_trims_and_ignores_whitespace_only() {
        let args = PagerArgs::try_parse_from(["grok", "  spaced  "]).expect("padded prompt parses");
        assert_eq!(args.initial_prompt(), Some("spaced"));
        let blank = PagerArgs::try_parse_from(["grok", "   "]).expect("blank prompt parses");
        assert_eq!(blank.initial_prompt(), None);
    }
    #[test]
    fn subcommand_takes_precedence_over_positional_prompt() {
        let args = PagerArgs::try_parse_from(["grok", "logout"]).expect("subcommand parses");
        assert!(matches!(args.command, Some(Command::Logout)));
        assert!(args.prompt.is_none());
    }
    #[test]
    fn usage_command_parses_session_and_optional_turn() {
        let session_only = PagerArgs::try_parse_from(["grok", "usage", "sess-1"])
            .expect("grok usage <session-id>");
        assert!(matches!(
            session_only.command,
            Some(Command::Usage(crate::usage_cmd::UsageArgs {
                ref session_id,
                turn: None,
            })) if session_id == "sess-1"
        ));
        let with_turn = PagerArgs::try_parse_from(["grok", "usage", "sess-1", "3"])
            .expect("grok usage <session-id> <turn>");
        assert!(matches!(
            with_turn.command,
            Some(Command::Usage(crate::usage_cmd::UsageArgs {
                ref session_id,
                turn: Some(3),
            })) if session_id == "sess-1"
        ));
    }
    #[test]
    fn p_flags_after_it_stay_flags_and_words_join() {
        let around = PagerArgs::try_parse_prepared([
            "grok",
            "-p",
            "hello",
            "--model",
            "grok-3",
            "world",
        ])
        .expect("flags after -p parse");
        assert_eq!(around.model.as_deref(), Some("grok-3"));
        assert_eq!(around.single.as_deref(), Some("hello world"));

        let resume = PagerArgs::try_parse_prepared([
            "grok",
            "-p",
            "--resume",
            "sess",
            "--model",
            "m",
            "fix",
            "the",
            "bug",
        ])
        .expect("resume after -p parses");
        assert_eq!(resume.resume_session.as_deref(), Some("sess"));
        assert_eq!(resume.model.as_deref(), Some("m"));
        assert_eq!(resume.single.as_deref(), Some("fix the bug"));
    }

    #[test]
    fn p_equals_flags_keep_their_value_and_leave_the_prompt() {
        let model = PagerArgs::try_parse_prepared([
            "grok",
            "-p",
            "--model=grok-4",
            "fix",
            "the",
            "bug",
        ])
        .expect("--model= keeps the prompt");
        assert_eq!(model.model.as_deref(), Some("grok-4"));
        assert_eq!(model.single.as_deref(), Some("fix the bug"));

        let format = PagerArgs::try_parse_prepared([
            "grok",
            "-p",
            "--output-format=json",
            "say",
            "hi",
        ])
        .expect("--output-format= keeps the prompt");
        assert_eq!(format.output_format, OutputFormat::Json);
        assert_eq!(format.single.as_deref(), Some("say hi"));

        let resume = PagerArgs::try_parse_prepared([
            "grok",
            "-p",
            "--resume=sess",
            "fix",
            "the",
            "bug",
        ])
        .expect("--resume= keeps the prompt");
        assert_eq!(resume.resume_session.as_deref(), Some("sess"));
        assert_eq!(resume.single.as_deref(), Some("fix the bug"));
    }

    #[test]
    fn bare_p_is_an_empty_prompt() {
        let args = PagerArgs::try_parse_prepared(["grok", "-p"]).expect("bare -p parses");
        assert_eq!(args.single.as_deref(), Some(""));
        assert!(args.command.is_none());
    }

    #[test]
    fn p_resume_flag_continue_conflict_is_one_sentence() {
        let argv = ["grok", "-p", "hello", "--resume", "sess", "--continue"];
        let err = PagerArgs::try_parse_from(argv).expect_err("resume and continue conflict");
        let line = clearer_p_resume_error_str(&argv, &err.to_string()).expect("clearer line");
        assert_eq!(line, "--resume and --continue cannot be used together");
        let flipped = ["grok", "-p", "hello", "--continue", "--resume", "sess"];
        let err = PagerArgs::try_parse_from(flipped).expect_err("continue and resume conflict");
        let line = clearer_p_resume_error_str(&flipped, &err.to_string()).expect("clearer line");
        assert_eq!(line, "--resume and --continue cannot be used together");
    }

    #[test]
    fn p_resume_flag_other_conflicts_stay_claps() {
        let argv = ["grok", "--minimal", "--fullscreen"];
        let err = PagerArgs::try_parse_from(argv).expect_err("screen modes conflict");
        assert!(clearer_p_resume_error_str(&argv, &err.to_string()).is_none());
        let interactive = ["grok", "--resume", "sess", "--continue"];
        let err = PagerArgs::try_parse_from(interactive).expect_err("conflict without -p");
        assert!(
            clearer_p_resume_error_str(&interactive, &err.to_string()).is_none(),
            "only grok -p --resume gets the shorter line"
        );
    }

    #[test]
    fn positional_prompt_conflicts_with_headless_single() {
        let err = PagerArgs::try_parse_from(["grok", "-p", "headless", "interactive"])
            .expect_err("positional prompt + --single must conflict");
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }
    #[test]
    fn worktree_flag_and_initial_prompt_combine() {
        let a = PagerArgs::try_parse_from(["grok", "do the thing", "-w"])
            .expect("prompt then bare -w parses");
        assert_eq!(a.initial_prompt(), Some("do the thing"));
        assert_eq!(a.worktree.as_deref(), Some(""));
        let b = PagerArgs::try_parse_from(["grok", "--worktree=feat", "do the thing"])
            .expect("--worktree=name + positional parses");
        assert_eq!(b.initial_prompt(), Some("do the thing"));
        assert_eq!(b.worktree.as_deref(), Some("feat"));
        let c = PagerArgs::try_parse_from(["grok", "-w", "x"]).expect("-w x parses");
        assert_eq!(c.worktree.as_deref(), Some("x"));
        assert_eq!(c.initial_prompt(), None);
    }
    #[test]
    fn trust_flag_parses_on_pager_and_alias() {
        let bare = PagerArgs::try_parse_from(["grok"]).expect("bare grok parses");
        assert!(bare.trust.is_none());
        let long = PagerArgs::try_parse_from(["grok", "--trust"]).expect("--trust parses");
        assert_eq!(long.trust.as_deref(), Some("folder"));
        let alias =
            PagerArgs::try_parse_from(["grok", "--trust-folder"]).expect("--trust-folder parses");
        assert_eq!(alias.trust.as_deref(), Some("folder"));
        let mcp = PagerArgs::try_parse_from(["grok", "--trust", "mcp"]).expect("--trust mcp");
        assert_eq!(mcp.trust.as_deref(), Some("mcp"));
    }
    #[test]
    fn reasoning_effort_and_effort_alias_parse_same_field() {
        let long = PagerArgs::try_parse_from(["grok", "--reasoning-effort", "high"])
            .expect("--reasoning-effort parses");
        assert_eq!(long.reasoning_effort.as_deref(), Some("high"));
        let alias =
            PagerArgs::try_parse_from(["grok", "--effort", "high"]).expect("--effort alias parses");
        assert_eq!(alias.reasoning_effort.as_deref(), Some("high"));
    }
    #[test]
    fn reasoning_effort_accepts_max_and_remapped_ids() {
        let max = PagerArgs::try_parse_from(["grok", "--effort", "max"]).expect("max parses");
        assert_eq!(max.reasoning_effort.as_deref(), Some("max"));
        let deep =
            PagerArgs::try_parse_from(["grok", "--reasoning-effort", "deep"]).expect("deep parses");
        assert_eq!(deep.reasoning_effort.as_deref(), Some("deep"));
    }
    #[test]
    fn reasoning_effort_last_flag_wins_when_both_names_set() {
        let args =
            PagerArgs::try_parse_from(["grok", "--reasoning-effort", "low", "--effort", "high"])
                .expect("both effort flag names parse");
        assert_eq!(args.reasoning_effort.as_deref(), Some("high"));
        let reverse =
            PagerArgs::try_parse_from(["grok", "--effort", "high", "--reasoning-effort", "low"])
                .expect("both effort flag names parse (reverse order)");
        assert_eq!(reverse.reasoning_effort.as_deref(), Some("low"));
    }
    #[test]
    fn agent_args_effort_alias_parses() {
        let args = PagerArgs::try_parse_from(["grok", "agent", "--effort", "max", "stdio"])
            .expect("agent --effort parses");
        let Command::Agent(agent) = args.command.expect("agent subcommand") else {
            panic!("expected agent subcommand");
        };
        assert_eq!(agent.reasoning_effort.as_deref(), Some("max"));
    }

    #[test]
    fn system_prompt_file_loads_the_override() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("prompt.txt");
        std::fs::write(&path, "YOU ARE A PIRATE.\n").expect("write prompt");
        let args = PagerArgs::try_parse_from([
            "grok",
            "--system-prompt-file",
            path.to_str().expect("utf-8 path"),
        ])
        .expect("flag parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("file reads")
                .as_deref(),
            Some("YOU ARE A PIRATE.\n")
        );
    }

    #[test]
    fn system_prompt_file_missing_is_an_error() {
        let args = PagerArgs::try_parse_from([
            "grok",
            "--system-prompt-file",
            "/no/such/grok-system-prompt.txt",
        ])
        .expect("flag parses");
        let err = args
            .resolve_system_prompt_override()
            .expect_err("missing file");
        assert!(
            err.to_string().contains("system prompt file"),
            "{err}"
        );
    }

    #[test]
    fn inline_system_prompt_still_resolves_without_a_file() {
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt", "inline text"])
            .expect("inline parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("inline")
                .as_deref(),
            Some("inline text")
        );
        let (text, warning) = system_prompt_value_or_file("inline text");
        assert_eq!(text, "inline text");
        assert!(warning.is_none());
        assert!(
            PagerArgs::try_parse_from([
                "grok",
                "--system-prompt",
                "inline",
                "--system-prompt-file",
                "prompt.txt",
            ])
            .is_err()
        );
        assert!(
            PagerArgs::try_parse_from([
                "grok",
                "--system-prompt",
                "inline",
                "--system-prompt-override",
                "other",
            ])
            .is_err()
        );
    }

    #[test]
    fn system_prompt_flag_reads_an_existing_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("prompt.txt");
        std::fs::write(&path, "FILE BODY\n").expect("write prompt");
        let value = path.to_str().expect("utf-8 path");
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt", value])
            .expect("flag parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("file reads")
                .as_deref(),
            Some("FILE BODY\n")
        );
        let (text, warning) = system_prompt_value_or_file(value);
        assert_eq!(text, "FILE BODY\n");
        assert!(warning.is_none(), "{warning:?}");
    }

    #[test]
    fn system_prompt_missing_path_keeps_the_value() {
        let value = "/no/such/grok-system-prompt.txt";
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt", value])
            .expect("flag parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("literal")
                .as_deref(),
            Some(value)
        );
        let (text, warning) = system_prompt_value_or_file(value);
        assert_eq!(text, value);
        assert_eq!(
            warning.as_deref(),
            Some(
                "warning: --system-prompt '/no/such/grok-system-prompt.txt': no such file; using the value as the prompt text"
            )
        );
        let (bare, bare_warning) = system_prompt_value_or_file("missing-prompt-name.txt");
        assert_eq!(bare, "missing-prompt-name.txt");
        assert!(bare_warning.is_none());
        let (tilde, tilde_warning) = system_prompt_value_or_file("~prompt");
        assert_eq!(tilde, "~prompt");
        assert!(tilde_warning.is_none());
    }

    #[test]
    fn system_prompt_directory_keeps_the_value() {
        let dir = tempfile::tempdir().expect("temp dir");
        let value = dir.path().to_str().expect("utf-8 path");
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt", value])
            .expect("flag parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("literal")
                .as_deref(),
            Some(value)
        );
        let (_, warning) = system_prompt_value_or_file(value);
        let warning = warning.expect("directory warns");
        assert!(
            warning.contains("not a regular file"),
            "{warning}"
        );
        assert!(warning.contains(value), "{warning}");
    }

    #[test]
    fn system_prompt_override_does_not_read_a_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("prompt.txt");
        std::fs::write(&path, "FILE BODY\n").expect("write prompt");
        let value = path.to_str().expect("utf-8 path");
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt-override", value])
            .expect("override parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("literal override")
                .as_deref(),
            Some(value)
        );
    }

    #[cfg(unix)]
    #[test]
    fn system_prompt_symlink_reads_the_target() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("prompt.txt");
        std::fs::write(&path, "LINK BODY\n").expect("write prompt");
        let link = dir.path().join("link.txt");
        std::os::unix::fs::symlink(&path, &link).expect("symlink");
        let value = link.to_str().expect("utf-8 path");
        let args = PagerArgs::try_parse_from(["grok", "--system-prompt", value])
            .expect("flag parses");
        assert_eq!(
            args.resolve_system_prompt_override()
                .expect("symlink reads")
                .as_deref(),
            Some("LINK BODY\n")
        );
    }

    #[cfg(unix)]
    #[test]
    fn system_prompt_unreadable_file_keeps_the_value() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("noperm.txt");
        std::fs::write(&path, "SECRET\n").expect("write prompt");
        let mut perms = std::fs::metadata(&path).expect("meta").permissions();
        perms.set_mode(0);
        std::fs::set_permissions(&path, perms).expect("chmod");
        let value = path.to_str().expect("utf-8 path");
        let (text, warning) = system_prompt_value_or_file(value);
        let readable = std::fs::read_to_string(&path).is_ok();
        if readable {
            assert_eq!(text, "SECRET\n");
            assert!(warning.is_none());
        } else {
            assert_eq!(text, value);
            let warning = warning.expect("read error warns");
            assert!(
                warning.contains("Permission denied"),
                "{warning}"
            );
            assert!(
                warning.contains("using the value as the prompt text"),
                "{warning}"
            );
        }
    }
}
