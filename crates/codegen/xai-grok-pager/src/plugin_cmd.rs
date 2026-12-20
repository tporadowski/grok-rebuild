//! `grok plugin` CLI subcommand: manage plugins and marketplace sources.
//!
//! Follows the `memory_cmd.rs`, `sessions_cmd.rs`, and `worktree_cmd` pattern: clap args and handler logic co-located in a dedicated module.
//! The pager's `main.rs` dispatches here with a one-liner.
//!
//! Business logic lives in `xai_grok_shell::plugin` and lower crates (`xai-grok-agent`, `xai-grok-plugin-marketplace`).
//! This module is a thin CLI wrapper: parse args, call ops, format output, emit telemetry.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::Subcommand;
use serde::Serialize;

use xai_grok_agent::plugins::install_registry::{InstallKind, InstallRegistry};
use xai_grok_agent::plugins::manifest::{ManifestLoadResult, PluginManifest, load_manifest};
use xai_grok_plugin_marketplace::SourceKind;
use xai_grok_plugin_marketplace::git::SourceCacheLease;
use xai_grok_shell::plugin::{self, RepoUpdateOutcome, UninstallError};

// ── JSON output types ───────────────────────────────────────────────

/// Typed entry for `grok plugin list --json`.
/// The `status` field is the discriminator.
/// `"installed"` entries have repo and path fields, `"available"` entries have description and component fields.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum PluginEntry {
    Installed {
        name: String,
        repo_key: String,
        version: Option<String>,
        path: PathBuf,
        source: String,
        marketplace: Option<String>,
    },
    Available {
        name: String,
        version: Option<String>,
        description: Option<String>,
        marketplace: String,
        skill_count: usize,
        has_hooks: bool,
        has_agents: bool,
        has_mcp: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        components: Option<xai_hooks_plugins_types::PluginComponents>,
    },
}

/// Typed entry for `grok plugin marketplace list --json` and `--format json`.
#[derive(Serialize)]
struct MarketplaceSourceEntry {
    name: String,
    kind: String,
    source: MarketplaceSourceDetail,
    #[serde(rename = "gitUrl", skip_serializing_if = "Option::is_none")]
    git_url: Option<String>,
    #[serde(rename = "gitRef", skip_serializing_if = "Option::is_none")]
    git_ref: Option<String>,
    scope: &'static str,
}

#[derive(Serialize)]
#[serde(untagged)]
enum MarketplaceSourceDetail {
    Git { url: String, branch: Option<String> },
    Local { path: PathBuf },
}

impl MarketplaceSourceDetail {
    fn kind(&self) -> &'static str {
        match self {
            Self::Git { .. } => "git",
            Self::Local { .. } => "local",
        }
    }
}

// ── CLI arg definitions ─────────────────────────────────────────────

#[derive(Debug, clap::Args, Clone)]
pub struct PluginArgs {
    #[command(subcommand)]
    pub command: PluginCommand,
}

#[derive(Debug, Subcommand, Clone)]
pub enum PluginCommand {
    /// List installed plugins
    List {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
        /// Include available plugins from marketplace sources. Requires --json.
        #[arg(long, requires = "json")]
        available: bool,
    },
    /// Install a plugin from a git URL or local path
    Install {
        /// Git URL, GitHub shorthand (user/repo), or local path.
        /// Supports @ref suffix (e.g. user/repo@v1.0) and #subdir.
        source: String,
        /// Trust the plugin immediately (skip confirmation prompt).
        #[arg(long)]
        trust: bool,
    },
    /// Uninstall an installed plugin by name
    #[command(visible_alias = "rm", visible_alias = "remove")]
    Uninstall {
        /// Plugin name (as shown by `grok plugin list`).
        name: String,
        /// Skip confirmation for multi-plugin repos.
        #[arg(long)]
        confirm: bool,
        /// Preserve the plugin's persistent data directory.
        #[arg(long)]
        keep_data: bool,
    },
    /// Update installed plugin(s)
    Update {
        /// Plugin name to update. Omit to update all.
        name: Option<String>,
    },
    /// Enable a disabled plugin
    Enable {
        /// Plugin name to enable.
        name: String,
    },
    /// Disable a plugin without uninstalling it
    Disable {
        /// Plugin name to disable.
        name: String,
    },
    /// Show a plugin's component inventory
    Details {
        /// Plugin name.
        name: String,
    },
    /// Validate a plugin manifest
    Validate {
        /// Path to plugin directory (default: current directory).
        #[arg(default_value = ".")]
        path: String,
    },
    /// Create a release git tag from the plugin's manifest version
    Tag {
        /// Path to plugin directory (default: current directory).
        #[arg(default_value = ".")]
        path: String,
        /// Push the tag to the remote after creating it.
        #[arg(long)]
        push: bool,
        /// Create the tag even if the working tree is dirty or tag exists.
        #[arg(long, short = 'f')]
        force: bool,
        /// Print what would be tagged without creating the tag.
        #[arg(long)]
        dry_run: bool,
    },
    /// Manage marketplace sources
    Marketplace(MarketplaceArgs),
}

#[derive(Debug, clap::Args, Clone)]
pub struct MarketplaceArgs {
    #[command(subcommand)]
    pub command: MarketplaceCommand,
}

/// `grok plugin marketplace list --format`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum MarketplaceListFormat {
    #[default]
    Text,
    Json,
}

#[derive(Debug, Subcommand, Clone)]
pub enum MarketplaceCommand {
    /// List configured marketplace sources and their plugins
    List {
        /// Emit machine-readable JSON output.
        #[arg(long, conflicts_with = "format")]
        json: bool,
        /// Output format; `json` is the same as `--json`
        #[arg(long, value_enum, default_value_t = MarketplaceListFormat::Text)]
        format: MarketplaceListFormat,
    },
    /// Add a marketplace source (git URL, GitHub shorthand, or local path)
    Add {
        /// Git URL, GitHub shorthand (e.g. user/repo), or local directory path.
        url: String,
        /// Add the source without reading it (e.g. for hosts only reachable on VPN).
        #[arg(long)]
        force: bool,
        /// Branch, tag, or commit to index (defaults to the default branch).
        #[arg(long = "git-ref", value_name = "ref")]
        git_ref: Option<String>,
    },
    /// Remove a marketplace source and uninstall its plugins
    Remove {
        /// Name, git URL, or local path of the source to remove.
        source: String,
    },
    /// Refresh marketplace source(s) and sync git caches
    Update {
        /// Source URL to refresh. Omit to refresh all.
        name: Option<String>,
    },
}

// ── Helpers ─────────────────────────────────────────────────────────

fn kind_label(kind: &InstallKind) -> String {
    match kind {
        InstallKind::Git { url, .. } => format!("git: {url}"),
        InstallKind::Local { source_path, .. } => format!("local: {}", source_path.display()),
    }
}

fn print_component_summary(manifest: &PluginManifest, root: &Path) {
    let skills = manifest.skill_dirs(root);
    let commands = manifest.command_dirs(root);
    let agents = manifest.agent_dirs(root);
    let has_hooks = manifest.hooks_path(root).is_some() || manifest.inline_hooks().is_some();
    let has_mcp =
        manifest.mcp_config_path(root).is_some() || manifest.inline_mcp_servers().is_some();
    let has_lsp =
        manifest.lsp_config_path(root).is_some() || manifest.inline_lsp_servers().is_some();
    println!(
        "  components: {} skill dir(s), {} command dir(s), {} agent dir(s){}{}{}",
        skills.len(),
        commands.len(),
        agents.len(),
        if has_hooks { ", hooks" } else { "" },
        if has_mcp { ", MCP servers" } else { "" },
        if has_lsp { ", LSP servers" } else { "" },
    );
}

fn abbreviated_commit(c: Option<&str>) -> &str {
    c.and_then(|s| s.get(..7.min(s.len()))).unwrap_or("?")
}

fn trust_prompt(subject: &str, source_arg: &str) -> String {
    format!(
        "Installing {subject} requires confirmation.\n\
         Plugins can run hooks, MCP servers, and skills on your machine, so installation needs explicit trust.\n\
         \n\
         To proceed, re-run with --trust:\n  grok plugin install {source_arg} --trust"
    )
}

// ── Top-level dispatch ──────────────────────────────────────────────

pub async fn run(args: PluginArgs) -> Result<()> {
    match args.command {
        PluginCommand::List { json, available } => cmd_list(json, available),
        PluginCommand::Install { source, trust } => cmd_install(&source, trust),
        PluginCommand::Uninstall {
            name,
            confirm,
            keep_data,
        } => cmd_uninstall(&name, confirm, keep_data),
        PluginCommand::Update { name } => cmd_update(name.as_deref()),
        PluginCommand::Enable { name } => cmd_enable(&name),
        PluginCommand::Disable { name } => cmd_disable(&name),
        PluginCommand::Details { name } => cmd_details(&name),
        PluginCommand::Validate { path } => cmd_validate(&path),
        PluginCommand::Tag {
            path,
            push,
            force,
            dry_run,
        } => cmd_tag(&path, push, force, dry_run),
        PluginCommand::Marketplace(mp) => run_marketplace(mp.command).await,
    }
}

// ── Plugin subcommands ──────────────────────────────────────────────

fn cmd_list(json: bool, available: bool) -> Result<()> {
    let registry = InstallRegistry::load();
    let repos = registry.list();

    if json {
        let mut entries = installed_plugins(&repos);
        if available {
            entries.extend(available_plugins(&registry));
        }
        println!("{}", serde_json::to_string_pretty(&entries)?);
    } else if repos.is_empty() {
        println!("No plugins installed. Run `grok plugin install --help` to get started.");
    } else {
        for (repo_key, repo) in &repos {
            let mp = repo
                .marketplace
                .as_ref()
                .map(|mp| format!(" ({})", mp.source_display_name))
                .unwrap_or_default();
            let names: Vec<&str> = repo.plugins.keys().map(|s| s.as_str()).collect();
            println!(
                "  {repo_key}: {} [{}]{mp}",
                names.join(", "),
                kind_label(&repo.kind)
            );
        }
    }
    Ok(())
}

fn installed_plugins(
    repos: &[(
        &str,
        &xai_grok_agent::plugins::install_registry::InstalledRepo,
    )],
) -> Vec<PluginEntry> {
    repos
        .iter()
        .flat_map(|(repo_key, repo)| {
            let source = match &repo.kind {
                InstallKind::Git { url, .. } => url.clone(),
                InstallKind::Local { source_path, .. } => source_path.display().to_string(),
            };
            let marketplace = repo
                .marketplace
                .as_ref()
                .map(|mp| mp.source_display_name.clone());
            repo.plugins
                .iter()
                .map(move |(name, plugin)| PluginEntry::Installed {
                    name: name.clone(),
                    repo_key: repo_key.to_string(),
                    version: plugin.version.clone(),
                    path: repo.path.clone(),
                    source: source.clone(),
                    marketplace: marketplace.clone(),
                })
        })
        .collect()
}

fn available_plugins(registry: &InstallRegistry) -> Vec<PluginEntry> {
    // Policy-filtered: blocked marketplaces are neither scanned nor advertised.
    let sources = xai_grok_shell::plugin::load_filtered_marketplace_sources();

    let mut entries = Vec::new();
    for source in &sources {
        let identity = source.identity();
        let root = resolve_marketplace_root(source);
        let Some((root, lease)) = root else { continue };

        for plugin in xai_grok_plugin_marketplace::scan_marketplace(&root).entries {
            let already_installed =
                xai_grok_plugin_marketplace::installer::find_installed_marketplace_plugin(
                    registry,
                    &identity,
                    &plugin.relative_path,
                )
                .is_some();
            if already_installed {
                continue;
            }
            entries.push(PluginEntry::Available {
                name: plugin.name,
                version: plugin.version,
                description: plugin.description,
                marketplace: source.name.clone(),
                skill_count: plugin.skill_count,
                has_hooks: plugin.has_hooks,
                has_agents: plugin.has_agents,
                has_mcp: plugin.has_mcp,
                components: plugin.components,
            });
        }
        drop(lease);
    }
    entries
}

fn resolve_marketplace_root(
    source: &xai_grok_plugin_marketplace::MarketplaceSource,
) -> Option<(std::path::PathBuf, Option<SourceCacheLease>)> {
    match &source.kind {
        SourceKind::Local { path } if path.is_dir() => Some((path.clone(), None)),
        SourceKind::Git { url, branch } => {
            let cache = xai_grok_plugin_marketplace::git::default_cache_root();
            xai_grok_plugin_marketplace::git::sync_source_cache_with_mode(
                url,
                branch.as_deref(),
                &cache,
                xai_grok_plugin_marketplace::git::SyncMode::UseTtl,
            )
            .map(|lease| (lease.path.clone(), Some(lease)))
            .map_err(|e| tracing::warn!("failed to sync marketplace {url}: {e}"))
            .ok()
        }
        _ => None,
    }
}

fn install_kind(is_git: bool) -> xai_grok_telemetry::events::InstallKind {
    if is_git {
        xai_grok_telemetry::events::InstallKind::Git
    } else {
        xai_grok_telemetry::events::InstallKind::Local
    }
}

fn log_plugin_installed(
    install_kind: xai_grok_telemetry::events::InstallKind,
    success: bool,
    error_category: Option<String>,
) {
    xai_grok_telemetry::session_ctx::log_event(xai_grok_telemetry::events::PluginInstalled {
        install_kind,
        success,
        trust: true,
        error_category,
    });
}

fn cmd_install(source: &str, trust: bool) -> Result<()> {
    if let Some(mref) = xai_grok_plugin_marketplace::install_resolve::parse_marketplace_ref(source)
    {
        return cmd_install_marketplace(source, &mref, trust);
    }

    let cwd = std::env::current_dir().unwrap_or_default();

    if !trust {
        use xai_grok_agent::plugins::git_install::{self, InstallSource};
        let subject = match git_install::parse_install_source(source, &cwd) {
            InstallSource::Git { url, .. } => format!("from git repo {url}"),
            InstallSource::Local { path, .. } => format!("from directory {}", path.display()),
        };
        eprintln!("{}", trust_prompt(&subject, source));
        std::process::exit(1);
    }

    match plugin::install_plugin(source, &cwd) {
        Ok(outcome) => {
            for w in &outcome.warnings {
                tracing::warn!("{w}");
            }
            log_plugin_installed(install_kind(!outcome.is_local), true, None);
            println!(
                "Installed {} plugin(s) from {source}: {}",
                outcome.plugin_names.len(),
                outcome.plugin_names.join(", "),
            );
            Ok(())
        }
        Err(e) => {
            // On failure we don't know the kind; default to Git (matches canonical).
            log_plugin_installed(
                xai_grok_telemetry::events::InstallKind::Git,
                false,
                Some(e.category()),
            );
            bail!("{e}");
        }
    }
}

fn cmd_install_marketplace(
    source: &str,
    mref: &xai_grok_plugin_marketplace::install_resolve::MarketplaceRef,
    trust: bool,
) -> Result<()> {
    if !trust {
        let from = match &mref.qualifier {
            Some(qualifier) => match plugin::resolve_qualified_source_name(qualifier) {
                Ok(_display) => qualifier.clone(),
                Err(e) => bail!("{e}"),
            },
            None => match plugin::resolve_marketplace_source_name(&mref.name, None) {
                Ok(display) => display,
                Err(e) => bail!("{e}"),
            },
        };
        let subject = format!("\"{}\" from marketplace \"{from}\"", mref.name);
        eprintln!("{}", trust_prompt(&subject, source));
        std::process::exit(1);
    }

    match plugin::install_marketplace_plugin(&mref.name, mref.qualifier.as_deref()) {
        Ok(outcome) => {
            for w in &outcome.warnings {
                tracing::warn!("{w}");
            }
            if outcome.already_installed {
                log_plugin_installed(
                    install_kind(outcome.source_is_git),
                    false,
                    Some("already_installed".to_string()),
                );
                let update_name = outcome
                    .plugin_names
                    .first()
                    .map(String::as_str)
                    .unwrap_or(&mref.name);
                println!(
                    "Plugin \"{}\" is already installed from {}. \
                     Run `grok plugin update {}` to update it.",
                    mref.name, outcome.source_display_name, update_name,
                );
                return Ok(());
            }
            log_plugin_installed(install_kind(outcome.source_is_git), true, None);
            if let Some(note) = &outcome.other_copies_note {
                println!("{note}");
            }
            println!(
                "Installed {} plugin(s) from {}: {}",
                outcome.plugin_names.len(),
                outcome.source_display_name,
                outcome.plugin_names.join(", "),
            );
            Ok(())
        }
        Err(e) => {
            // On failure we don't know the kind; default to Git (matches canonical).
            log_plugin_installed(
                xai_grok_telemetry::events::InstallKind::Git,
                false,
                Some(e.category()),
            );
            bail!("{e}");
        }
    }
}

fn cmd_uninstall(name: &str, confirm: bool, keep_data: bool) -> Result<()> {
    match plugin::uninstall_plugin(name, confirm, keep_data) {
        Ok(outcome) => {
            xai_grok_telemetry::session_ctx::log_event(
                xai_grok_telemetry::events::PluginUninstalled {
                    confirmed: true,
                    success: true,
                },
            );
            let suffix = if keep_data { " (data preserved)" } else { "" };
            println!(
                "Uninstalled {} plugin(s): {}{suffix}",
                outcome.removed_plugins.len(),
                outcome.removed_plugins.join(", "),
            );
            Ok(())
        }
        Err(UninstallError::NeedsConfirm {
            name,
            repo_key,
            other_plugins,
            total,
        }) => bail!(
            "Plugin \"{name}\" belongs to repo \"{repo_key}\" which also contains:\n\
             {}\n\n\
             Uninstalling will remove all {total} plugin(s). To proceed:\n\
               grok plugin uninstall {name} --confirm",
            other_plugins
                .iter()
                .map(|p| format!("  - {p}"))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        Err(
            e @ (UninstallError::NotFound { .. }
            | UninstallError::RegistryLock { .. }
            | UninstallError::RegistrySave { .. }),
        ) => {
            bail!("{e}")
        }
    }
}

fn cmd_update(name: Option<&str>) -> Result<()> {
    let outcomes = plugin::update_plugins(name).map_err(|e| anyhow::anyhow!("{e}"))?;

    if outcomes.is_empty() {
        println!("No installed plugins to update.");
        return Ok(());
    }

    for o in &outcomes {
        match o {
            RepoUpdateOutcome::Updated {
                repo_key,
                old_commit,
                new_commit,
            } => {
                println!(
                    "{repo_key}: updated ({} -> {})",
                    abbreviated_commit(old_commit.as_deref()),
                    abbreviated_commit(new_commit.as_deref()),
                );
            }
            RepoUpdateOutcome::AlreadyUpToDate { repo_key } => {
                println!("{repo_key}: already up to date");
            }
            RepoUpdateOutcome::Pinned { repo_key, ref_name } => {
                println!("{repo_key}: pinned to {ref_name}, skipping");
            }
            RepoUpdateOutcome::LiveLocal { repo_key } => {
                println!("{repo_key}: local symlink, already live");
            }
            RepoUpdateOutcome::Failed { repo_key, error } => {
                eprintln!("{repo_key}: update failed: {error}");
            }
        }
    }
    if let Some(summary) = update_failure_summary(&outcomes) {
        bail!("{summary}");
    }
    Ok(())
}

/// Nonzero-exit summary when any repo update failed (policy blocks, sync
/// errors), so scripts and CI can detect the failure; `None` when all passed.
fn update_failure_summary(outcomes: &[RepoUpdateOutcome]) -> Option<String> {
    let reasons: Vec<String> = outcomes
        .iter()
        .filter_map(|outcome| match outcome {
            RepoUpdateOutcome::Failed { repo_key, error } => {
                let reason = plugin::action_reason_sentence(error);
                Some(if reason.is_empty() {
                    repo_key.clone()
                } else {
                    format!("{repo_key}: {reason}")
                })
            }
            _ => None,
        })
        .collect();
    if reasons.is_empty() {
        return None;
    }
    Some(format!(
        "{} of {} plugin update(s) failed: {}",
        reasons.len(),
        outcomes.len(),
        reasons.join("; ")
    ))
}

fn cmd_enable(name: &str) -> Result<()> {
    let registry = InstallRegistry::load();
    if registry.find_plugin(name).is_none() {
        bail!("{}", plugin::plugin_not_found_message(name));
    }
    if let Err(e) = xai_grok_shell::config::remove_disabled_plugin(name) {
        tracing::warn!("failed to remove from disabled list: {e}");
    }
    xai_grok_shell::config::add_enabled_plugin(name)
        .map_err(|e| anyhow::anyhow!("Failed to enable plugin: {e}"))?;
    println!("Enabled plugin: {name}");
    Ok(())
}

fn cmd_disable(name: &str) -> Result<()> {
    let registry = InstallRegistry::load();
    if registry.find_plugin(name).is_none() {
        bail!("{}", plugin::plugin_not_found_message(name));
    }
    if let Err(e) = xai_grok_shell::config::remove_enabled_plugin(name) {
        tracing::warn!("failed to remove from enabled list: {e}");
    }
    xai_grok_shell::config::add_disabled_plugin(name)
        .map_err(|e| anyhow::anyhow!("Failed to disable plugin: {e}"))?;
    println!("Disabled plugin: {name}");
    Ok(())
}

fn cmd_details(name: &str) -> Result<()> {
    let registry = InstallRegistry::load();
    let (repo_key, repo, _) = registry.find_plugin(name).ok_or_else(|| {
        anyhow::anyhow!("{}", plugin::plugin_not_found_message(name))
    })?;

    let mp = repo
        .marketplace
        .as_ref()
        .map(|mp| format!("\n  source: {}", mp.source_display_name))
        .unwrap_or_default();

    println!("{repo_key}");
    println!("  path: {}", repo.path.display());
    println!("  kind: {}{mp}", kind_label(&repo.kind));
    println!("  installed: {}", repo.installed_at);
    println!("  updated: {}", repo.updated_at);
    println!("  plugins ({}):", repo.plugins.len());
    for (pname, p) in &repo.plugins {
        let ver = p
            .version
            .as_deref()
            .map(|v| format!(" v{v}"))
            .unwrap_or_default();
        let sub = p
            .subdir
            .as_deref()
            .map(|s| format!(" (subdir: {s})"))
            .unwrap_or_default();
        println!("    {pname}{ver}{sub}");
    }

    if let Ok(ManifestLoadResult::Found(manifest)) = load_manifest(&repo.path) {
        if let Some(ref desc) = manifest.description {
            println!("  description: {desc}");
        }
        print_component_summary(&manifest, &repo.path);
    }
    Ok(())
}

fn cmd_validate(path: &str) -> Result<()> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        bail!("Not a directory: {path}");
    }
    match load_manifest(&root) {
        Ok(ManifestLoadResult::Found(manifest)) => {
            manifest
                .validate()
                .map_err(|e| anyhow::anyhow!("Manifest validation failed: {e}"))?;
            println!("Plugin manifest is valid");
            println!("  name: {}", manifest.name);
            if let Some(ref v) = manifest.version {
                println!("  version: {v}");
            }
            if let Some(ref d) = manifest.description {
                println!("  description: {d}");
            }
            print_component_summary(&manifest, &root);
            Ok(())
        }
        Ok(ManifestLoadResult::NotFound) => {
            println!(
                "No plugin.json found. Grok discovers skills, agents, and hooks \
                 automatically from standard directories. A manifest is only needed \
                 for custom paths or metadata."
            );
            Ok(())
        }
        Err(e) => bail!("Failed to load manifest: {e}"),
    }
}

fn cmd_tag(path: &str, push: bool, force: bool, dry_run: bool) -> Result<()> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        bail!("Not a directory: {path}");
    }
    let version = match load_manifest(&root) {
        Ok(ManifestLoadResult::Found(m)) => m.version.ok_or_else(|| {
            anyhow::anyhow!(
                "No `version` field in plugin.json. Set a version to use `grok plugin tag`."
            )
        })?,
        Ok(ManifestLoadResult::NotFound) => bail!("No plugin.json found in {path}."),
        Err(e) => bail!("Failed to load manifest: {e}"),
    };

    let tag = format!(
        "v{}",
        version
            .strip_prefix('v')
            .or_else(|| version.strip_prefix('V'))
            .unwrap_or(&version)
    );

    if !force {
        let out = std::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&root)
            .output()?;
        if !out.stdout.is_empty() {
            bail!("Working tree is dirty. Commit changes first, or use --force.");
        }
    }

    if dry_run {
        println!("Would create tag: {tag}");
        if push {
            println!("Would push tag to remote");
        }
        return Ok(());
    }

    let mut cmd = std::process::Command::new("git");
    cmd.args(["tag", &tag]);
    if force {
        cmd.arg("--force");
    }
    let out = cmd.current_dir(&root).output()?;
    if !out.status.success() {
        bail!(
            "Failed to create tag: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    println!("Created tag: {tag}");

    if push {
        let mut push_cmd = std::process::Command::new("git");
        push_cmd.args(["push", "origin", &tag]);
        if force {
            push_cmd.arg("--force");
        }
        let out = push_cmd.current_dir(&root).output()?;
        if !out.status.success() {
            bail!(
                "Failed to push tag: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        println!("Pushed tag {tag} to origin");
    }
    Ok(())
}

// ── Marketplace subcommands ─────────────────────────────────────────

async fn run_marketplace(cmd: MarketplaceCommand) -> Result<()> {
    // Policy-filtered: list/update must not touch blocked marketplaces.
    let sources = xai_grok_shell::plugin::load_filtered_marketplace_sources();

    match cmd {
        MarketplaceCommand::List { json, format } => {
            marketplace_list(&sources, json || format == MarketplaceListFormat::Json)
        }
        MarketplaceCommand::Add { url, force, git_ref } => {
            marketplace_add(&url, force, git_ref.as_deref())
        }
        // Remove is cleanup, not bypass: it must find blocked sources too.
        MarketplaceCommand::Remove { source } => {
            marketplace_remove(&xai_grok_shell::plugin::load_marketplace_sources(), &source)
        }
        MarketplaceCommand::Update { name } => marketplace_update(&sources, name.as_deref()),
    }
}

fn marketplace_list(
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
    json: bool,
) -> Result<()> {
    print!("{}", render_marketplace_list(sources, json)?);
    Ok(())
}

fn render_marketplace_list(
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
    json: bool,
) -> Result<String> {
    if json {
        let entries: Vec<MarketplaceSourceEntry> = sources
            .iter()
            .map(|s| {
                let detail = match &s.kind {
                    SourceKind::Git { url, branch } => MarketplaceSourceDetail::Git {
                        url: url.clone(),
                        branch: branch.clone(),
                    },
                    SourceKind::Local { path } => {
                        MarketplaceSourceDetail::Local { path: path.clone() }
                    }
                };
                let (git_url, git_ref) = match &s.kind {
                    SourceKind::Git { url, branch } => (
                        Some(url.clone()),
                        branch.as_deref().map(marketplace_git_ref_display),
                    ),
                    SourceKind::Local { .. } => (None, None),
                };
                MarketplaceSourceEntry {
                    name: s.name.clone(),
                    kind: detail.kind().to_string(),
                    source: detail,
                    git_url,
                    git_ref,
                    scope: "local",
                }
            })
            .collect();
        return Ok(format!("{}\n", serde_json::to_string_pretty(&entries)?));
    }
    Ok(marketplace_list_text(sources))
}

/// `gitRef` drops one `refs/heads/` or `refs/tags/` prefix when the rest is not empty.
fn marketplace_git_ref_display(branch: &str) -> String {
    for prefix in ["refs/heads/", "refs/tags/"] {
        if let Some(rest) = branch.strip_prefix(prefix) {
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }
    branch.to_string()
}

/// Plain `marketplace list`: names padded to the longest, then `local`, then the identity.
/// The middle word is `local` for a path and for a git URL. JSON keeps `kind` as `git` or `local`.
fn marketplace_list_text(sources: &[xai_grok_plugin_marketplace::MarketplaceSource]) -> String {
    if sources.is_empty() {
        return "No marketplaces configured.\n".to_string();
    }
    let width = sources
        .iter()
        .map(|source| source.name.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    for source in sources {
        let pad = width.saturating_sub(source.name.chars().count());
        out.push_str(&source.name);
        out.push_str(&" ".repeat(pad + 2));
        out.push_str("local   ");
        out.push_str(&source.identity());
        out.push('\n');
    }
    out
}

fn no_marketplace_match(
    input: &str,
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
) -> String {
    if sources.is_empty() {
        format!("No marketplace matches \"{input}\".")
    } else {
        let names = sources
            .iter()
            .map(|source| source.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        format!("No marketplace matches \"{input}\". Available: {names}")
    }
}

struct MarketplaceCliText {
    stdout: String,
    stderr: String,
    failed: bool,
}

fn emit_marketplace_text(text: MarketplaceCliText) -> Result<()> {
    if !text.stdout.is_empty() {
        print!("{}", text.stdout);
    }
    if !text.stderr.is_empty() {
        eprintln!("{}", text.stderr);
    }
    if text.failed {
        Err(anyhow::Error::new(MarketplaceReportedFailure))
    } else {
        Ok(())
    }
}

/// Marker for a marketplace failure whose stderr was already written.
/// The process wrapper must not prefix it with `Error:`.
#[derive(Debug)]
pub struct MarketplaceReportedFailure;

impl std::fmt::Display for MarketplaceReportedFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("marketplace failure already reported")
    }
}

impl std::error::Error for MarketplaceReportedFailure {}

/// True when marketplace stderr was already printed.
pub fn marketplace_failure_already_reported(err: &anyhow::Error) -> bool {
    err.chain()
        .any(|cause| cause.is::<MarketplaceReportedFailure>())
}

const MARKETPLACE_ADD_TIP: &str =
    "Tip: use /plugins in interactive mode to install plugins from this marketplace.";

#[derive(Debug)]
struct MarketplaceAddReport {
    /// Stderr written on success (the git fetch line). Empty for a local add or `--force`.
    stderr: String,
    stdout: String,
}

fn marketplace_add(url: &str, force: bool, git_ref: Option<&str>) -> Result<()> {
    finish_marketplace_add(marketplace_add_report(
        &xai_grok_config::grok_home(),
        &xai_grok_plugin_marketplace::git::default_cache_root(),
        &xai_grok_shell::plugin::load_marketplace_sources(),
        url,
        force,
        git_ref,
    ))
}

fn finish_marketplace_add(result: Result<MarketplaceAddReport, String>) -> Result<()> {
    match result {
        Ok(report) => {
            if !report.stderr.is_empty() {
                eprintln!("{}", report.stderr);
            }
            print!("{}", report.stdout);
            Ok(())
        }
        Err(message) => {
            eprintln!("{message}");
            Err(anyhow::Error::new(MarketplaceReportedFailure))
        }
    }
}

/// Add a marketplace source under `grok_home`, reading plugins unless `force`.
/// Errors are the stderr text, with no `Error:` prefix.
fn marketplace_add_report(
    grok_home: &Path,
    cache_root: &Path,
    existing: &[xai_grok_plugin_marketplace::MarketplaceSource],
    url: &str,
    force: bool,
    git_ref: Option<&str>,
) -> Result<MarketplaceAddReport, String> {
    use xai_grok_shell::plugin::MarketplaceAddInput;

    let url = url.trim();
    if url.is_empty() {
        return Err("URL cannot be empty.".to_string());
    }

    let cwd = std::env::current_dir().unwrap_or_default();
    let input = plugin::classify_marketplace_add_input(url, &cwd);
    let git_ref = marketplace_git_ref_pin(&input, git_ref, force).map_err(|e| e.to_string())?;

    // Fail fast on missing local paths: otherwise a path input is stored as a git URL and only errors after network clone attempts
    if let MarketplaceAddInput::LocalPath(path) = &input
        && !path.is_dir()
    {
        return Err(format!(
            "Local marketplace path not found (or is not a directory): {}",
            path.display()
        ));
    }

    let identity = match &input {
        MarketplaceAddInput::GitUrl(u) => u.clone(),
        MarketplaceAddInput::LocalPath(p) => p.display().to_string(),
    };

    let allowlist =
        &xai_grok_workspace::permission::resolution::managed_settings().marketplace_allowlist;
    if let Some(reason) = allowlist.add_block_reason(&identity) {
        return Err(format!("Marketplace source blocked: {reason}"));
    }

    // Dedupe against the FULL unfiltered source list by canonical git-URL identity, mirroring the
    // shell modal twin; the locked add core below re-checks under the flock.
    let already_configured = match &input {
        MarketplaceAddInput::GitUrl(git_url) => {
            use xai_grok_workspace::permission::resolution::normalize_git_url;
            let normalized = normalize_git_url(git_url);
            existing.iter().any(|s| {
                matches!(&s.kind, SourceKind::Git { url: u, .. }
                    if normalize_git_url(u) == normalized)
            })
        }
        MarketplaceAddInput::LocalPath(path) => existing
            .iter()
            .any(|s| matches!(&s.kind, SourceKind::Local { path: p } if p == path)),
    };
    if already_configured {
        return Err(format!("Marketplace source already configured: {identity}"));
    }

    let mut stderr = String::new();
    let plugins = if force {
        None
    } else {
        let root = match &input {
            MarketplaceAddInput::LocalPath(path) => path.clone(),
            MarketplaceAddInput::GitUrl(git_url) => {
                stderr = format!("Fetching plugins from {git_url}...");
                match xai_grok_plugin_marketplace::git::sync_source_cache(
                    git_url,
                    git_ref.as_deref(),
                    cache_root,
                ) {
                    Ok(path) => path,
                    Err(e) => {
                        if xai_grok_plugin_marketplace::git::is_pinned_commit_mismatch(&e) {
                            return Err(format!(
                                "{stderr}\nNot adding \"{git_url}\": {e}"
                            ));
                        }
                        return Err(format!(
                            "{stderr}\n{e}\nNot adding \"{git_url}\": the git repository there could not be fetched. Re-run with --force to add it anyway (e.g. a host only reachable on VPN)."
                        ));
                    }
                }
            }
        };
        let names: Vec<String> = xai_grok_plugin_marketplace::scan_marketplace(&root)
            .entries
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        if names.is_empty() {
            let place = match &input {
                MarketplaceAddInput::LocalPath(path) => path.display().to_string(),
                MarketplaceAddInput::GitUrl(git_url) => git_url.clone(),
            };
            let mut message = String::new();
            if !stderr.is_empty() {
                message.push_str(&stderr);
                message.push('\n');
            }
            message.push_str(&format!(
                "No installable plugins found in {place}\nRe-run with --force to add it anyway."
            ));
            return Err(message);
        }
        Some(names)
    };

    let is_official = matches!(&input, MarketplaceAddInput::GitUrl(u)
        if xai_grok_plugin_marketplace::is_official_source_url(u));
    let name = if is_official {
        xai_grok_plugin_marketplace::OFFICIAL_SOURCE_NAME.to_string()
    } else {
        match &input {
            MarketplaceAddInput::GitUrl(u) => plugin::name_from_url(u),
            MarketplaceAddInput::LocalPath(p) => plugin::name_from_path(p),
        }
    };

    // Shared locked add core (same as the shell modal): init flock across the
    // read-modify-write, idempotent normalized dedup, atomic replace.
    let _flock = xai_grok_shell::util::config::acquire_init_lock(grok_home)
        .map_err(|e| format!("failed to lock config: {e}"))?;
    plugin::add_marketplace_source(
        &grok_home.join(xai_grok_config::USER_CONFIG_FILENAME),
        &name,
        &input,
        is_official,
        git_ref.as_deref(),
    )
    .map_err(|e| format!("failed to write config: {e}"))?;

    Ok(MarketplaceAddReport {
        stderr,
        stdout: marketplace_added_stdout(&name, plugins.as_deref()),
    })
}

fn marketplace_added_stdout(name: &str, plugins: Option<&[String]>) -> String {
    let mut out = String::new();
    match plugins {
        Some(names) => {
            let label = if names.len() == 1 {
                "plugin"
            } else {
                "plugins"
            };
            out.push_str(&format!(
                "✓ Added marketplace {name} ({} {label})\n",
                names.len()
            ));
            for plugin_name in names {
                out.push_str(&format!("  {plugin_name}\n"));
            }
        }
        None => out.push_str(&format!("✓ Added marketplace {name}\n")),
    }
    out.push_str(MARKETPLACE_ADD_TIP);
    out.push('\n');
    out
}

/// `--git-ref` pins a git source. A local path cannot take one, and a blank ref is refused.
fn marketplace_git_ref_pin(
    input: &xai_grok_shell::plugin::MarketplaceAddInput,
    git_ref: Option<&str>,
    force: bool,
) -> Result<Option<String>> {
    let Some(raw) = git_ref else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("empty git ref");
    }
    let xai_grok_shell::plugin::MarketplaceAddInput::GitUrl(url) = input else {
        bail!("--git-ref applies to a git URL, not a local path.");
    };
    xai_grok_agent::plugins::git_install::validate_git_ref(trimmed)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    xai_grok_plugin_marketplace::git::stored_marketplace_git_ref(url, trimmed, force)
        .map(Some)
        .map_err(|e| anyhow::anyhow!("Not adding \"{url}\": {e}"))
}

/// Resolve `remove` input to a source: exact name match first, then the same URL or path matching `marketplace add` uses.
fn find_removal_source<'a>(
    sources: &'a [xai_grok_plugin_marketplace::MarketplaceSource],
    input: &str,
    cwd: &Path,
) -> Result<&'a xai_grok_plugin_marketplace::MarketplaceSource, String> {
    let mut by_name = sources.iter().filter(|s| s.name == input);
    if let Some(first) = by_name.next() {
        if by_name.next().is_some() {
            let identities: Vec<String> = sources
                .iter()
                .filter(|s| s.name == input)
                .map(|s| s.identity())
                .collect();
            return Err(format!(
                "Multiple sources are named \"{input}\"; remove by URL/path instead: {}",
                identities.join(", ")
            ));
        }
        return Ok(first);
    }

    let expanded = plugin::expand_github_shorthand(input);
    // Full git-URL normalization (`.git`, host case, scp-vs-https spelling),
    // same matching `marketplace add` dedupes with.
    use xai_grok_workspace::permission::resolution::normalize_git_url;
    let norm = normalize_git_url(input);
    let exp_norm = normalize_git_url(&expanded);
    // Loaded local sources carry expanded paths, so expand `~` and relative inputs the same way `marketplace add` does before comparing
    let local_input = match plugin::classify_marketplace_add_input(input, cwd) {
        xai_grok_shell::plugin::MarketplaceAddInput::LocalPath(p) => Some(p),
        _ => None,
    };

    sources
        .iter()
        .find(|s| match &s.kind {
            SourceKind::Git { url: u, .. } => {
                let un = normalize_git_url(u);
                un == norm || un == exp_norm
            }
            SourceKind::Local { path } => {
                path.display().to_string() == input
                    || local_input.as_ref().is_some_and(|p| p == path)
            }
        })
        .ok_or_else(|| no_marketplace_match(input, sources))
}

fn marketplace_remove(
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
    name_or_url: &str,
) -> Result<()> {
    let input = name_or_url.trim();
    if input.is_empty() {
        return reported_marketplace_error(
            "Provide the source name, git URL, or local path to remove.",
        );
    }
    let cwd = std::env::current_dir().unwrap_or_default();
    let source = match find_removal_source(sources, input, &cwd) {
        Ok(source) => source,
        Err(message) => return reported_marketplace_error(&message),
    };

    let identity = source.identity();

    // Uninstall + config rewrite under the init flock with atomic replace, mirroring the shell
    // modal twin (`remove_source_locked`); an unlocked remove is the lost-update race.
    let grok_home = xai_grok_config::grok_home();
    let _flock = xai_grok_shell::util::config::acquire_init_lock(&grok_home)?;

    let _uninstalled = plugin::uninstall_marketplace_source_plugins(&identity)
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    // Shared remove-write core (same as the shell modal): config.toml with the
    // official flag folded in, JSON stores as fallback.
    let config_path = grok_home.join(xai_grok_config::USER_CONFIG_FILENAME);
    if plugin::remove_marketplace_source_from_stores(&config_path, &identity)?
        == plugin::MarketplaceSourceRemoval::NotFound
    {
        eprintln!(
            "Warning: source was found but could not be removed from config files.\n\
             It may be defined in a managed or read-only settings file."
        );
    }

    println!("✓ Removed marketplace {}", source.name);
    Ok(())
}

fn reported_marketplace_error(message: &str) -> Result<()> {
    eprintln!("{message}");
    Err(anyhow::Error::new(MarketplaceReportedFailure))
}

fn marketplace_update(
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
    name: Option<&str>,
) -> Result<()> {
    let cwd = std::env::current_dir().unwrap_or_default();
    emit_marketplace_text(marketplace_update_with_cache_root(
        sources,
        name,
        &xai_grok_plugin_marketplace::git::default_cache_root(),
        &cwd,
    ))
}

fn marketplace_update_with_cache_root(
    sources: &[xai_grok_plugin_marketplace::MarketplaceSource],
    name: Option<&str>,
    cache_root: &Path,
    cwd: &Path,
) -> MarketplaceCliText {
    if name.is_none() && sources.is_empty() {
        return MarketplaceCliText {
            stdout: "No marketplaces configured.\n".to_string(),
            stderr: String::new(),
            failed: false,
        };
    }

    let selected: Vec<&xai_grok_plugin_marketplace::MarketplaceSource> = if let Some(filter) = name
    {
        let by_name: Vec<_> = sources
            .iter()
            .filter(|source| source.name == filter)
            .collect();
        if !by_name.is_empty() {
            by_name
        } else {
            match find_removal_source(sources, filter, cwd) {
                Ok(source) => vec![source],
                Err(message) => {
                    return MarketplaceCliText {
                        stdout: String::new(),
                        stderr: message,
                        failed: true,
                    };
                }
            }
        }
    } else {
        sources.iter().collect()
    };

    let mut lines = Vec::new();
    let mut errors = Vec::new();
    for source in selected {
        match indexed_plugin_count(source, cache_root) {
            Ok(count) => {
                let label = if count == 1 { "plugin" } else { "plugins" };
                lines.push(format!(
                    "✓ Updated marketplace {}: {count} {label} indexed",
                    source.name
                ));
            }
            Err(error) => errors.push(format!("{}: {error}", source.name)),
        }
    }

    MarketplaceCliText {
        stdout: if lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", lines.join("\n"))
        },
        stderr: errors.join("\n"),
        failed: !errors.is_empty(),
    }
}

/// Refresh a git source, then count installable plugins. A local source is scanned in place.
fn indexed_plugin_count(
    source: &xai_grok_plugin_marketplace::MarketplaceSource,
    cache_root: &Path,
) -> Result<usize, String> {
    let root = match &source.kind {
        SourceKind::Local { path } => path.clone(),
        SourceKind::Git { url, branch } => {
            xai_grok_plugin_marketplace::git::force_sync_source_cache(
                url,
                branch.as_deref(),
                cache_root,
            )?
        }
    };
    let count = xai_grok_plugin_marketplace::scan_marketplace(&root)
        .entries
        .len();
    if count == 0 {
        Err("no installable plugins found".to_string())
    } else {
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xai_grok_plugin_marketplace::MarketplaceSource;

    /// `grok plugin update` must exit nonzero when any update failed (e.g.
    /// every update policy-blocked), so scripts can detect the block.
    #[test]
    fn update_failure_summary_reports_failed_outcomes() {
        let outcomes = vec![
            RepoUpdateOutcome::AlreadyUpToDate {
                repo_key: "ok-repo".into(),
            },
            RepoUpdateOutcome::Failed {
                repo_key: "blocked-repo".into(),
                error: "Plugin update blocked: source not in strictKnownMarketplaces".into(),
            },
        ];
        assert_eq!(
            update_failure_summary(&outcomes).as_deref(),
            Some("1 of 2 plugin update(s) failed: blocked-repo: Plugin update blocked: source not in strictKnownMarketplaces")
        );
        let (first, _) = outcomes.split_at_checked(1).expect("two outcomes");
        assert_eq!(update_failure_summary(first), None);
    }

    /// A failed update's error is the reason, in the same sentence as the count.
    #[test]
    fn update_failure_summary_includes_each_reason_in_one_sentence() {
        let outcomes = vec![
            RepoUpdateOutcome::Failed {
                repo_key: "blocked-repo".into(),
                error: "Plugin update blocked: source not in strictKnownMarketplaces".into(),
            },
            RepoUpdateOutcome::Failed {
                repo_key: "other".into(),
                error: "Git sync failed.\nCould not read from remote.".into(),
            },
        ];
        let summary = update_failure_summary(&outcomes).expect("failures");
        assert_eq!(
            summary,
            "2 of 2 plugin update(s) failed: blocked-repo: Plugin update blocked: source not in strictKnownMarketplaces; other: Git sync failed; could not read from remote"
        );
        assert_eq!(summary.lines().count(), 1, "{summary}");
    }

    fn removal_fixture() -> Vec<MarketplaceSource> {
        vec![
            MarketplaceSource {
                name: "jira".into(),
                kind: SourceKind::Git {
                    url: "https://nova.example.com:4466/mcp/jira".into(),
                    branch: None,
                },
            },
            MarketplaceSource {
                name: "official".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/xai-org/plugin-marketplace.git".into(),
                    branch: None,
                },
            },
            MarketplaceSource {
                name: "local".into(),
                kind: SourceKind::Local {
                    path: "/tmp/my-marketplace".into(),
                },
            },
        ]
    }

    #[test]
    fn marketplace_list_json_adds_git_url_ref_and_scope() {
        let sources = [
            MarketplaceSource {
                name: "heads".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/heads.git".into(),
                    branch: Some("refs/heads/feature/foo".into()),
                },
            },
            MarketplaceSource {
                name: "tags".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/tags.git".into(),
                    branch: Some("refs/tags/v1.2.3".into()),
                },
            },
            MarketplaceSource {
                name: "sha".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/sha.git".into(),
                    branch: Some("0123456789abcdef0123456789abcdef01234567".into()),
                },
            },
            MarketplaceSource {
                name: "empty".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/empty.git".into(),
                    branch: Some(String::new()),
                },
            },
            MarketplaceSource {
                name: "bare-prefix".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/h.git".into(),
                    branch: Some("refs/heads/".into()),
                },
            },
            MarketplaceSource {
                name: "remotes".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/r.git".into(),
                    branch: Some("refs/remotes/origin/main".into()),
                },
            },
            MarketplaceSource {
                name: "double".into(),
                kind: SourceKind::Git {
                    url: "https://github.com/example/d.git".into(),
                    branch: Some("refs/heads/refs/tags/v1".into()),
                },
            },
        ];
        let json = render_marketplace_list(&sources, false).unwrap();
        assert!(json.contains("heads"), "{json}");
        assert!(!json.contains("gitUrl"), "{json}");
        let json = render_marketplace_list(&sources, true).unwrap();
        assert!(json.contains("\"gitRef\": \"feature/foo\""), "{json}");
        assert!(json.contains("\"gitRef\": \"v1.2.3\""), "{json}");
        assert!(
            json.contains("\"gitRef\": \"0123456789abcdef0123456789abcdef01234567\""),
            "{json}"
        );
        assert!(json.contains("\"gitRef\": \"\""), "{json}");
        assert!(json.contains("\"gitRef\": \"refs/heads/\""), "{json}");
        assert!(
            json.contains("\"gitRef\": \"refs/remotes/origin/main\""),
            "{json}"
        );
        assert!(json.contains("\"gitRef\": \"refs/tags/v1\""), "{json}");
        assert_eq!(json.matches("\"scope\": \"local\"").count(), 7, "{json}");
    }

    #[test]
    fn marketplace_list_format_matches_json_and_rejects_both() {
        use clap::Parser;
        #[derive(Parser)]
        struct Wrap {
            #[command(subcommand)]
            command: PluginCommand,
        }
        let parse = |args: &[&str]| {
            let mut all = vec!["grok"];
            all.extend_from_slice(args);
            Wrap::try_parse_from(all).map(|wrap| wrap.command)
        };
        let PluginCommand::Marketplace(mp) =
            parse(&["marketplace", "list", "--format", "json"]).expect("format json")
        else {
            panic!("expected marketplace");
        };
        let MarketplaceCommand::List { json, format } = mp.command else {
            panic!("expected list");
        };
        assert!(!json);
        assert_eq!(format, MarketplaceListFormat::Json);

        let PluginCommand::Marketplace(mp) =
            parse(&["marketplace", "list", "--json"]).expect("--json")
        else {
            panic!("expected marketplace");
        };
        let MarketplaceCommand::List { json, format } = mp.command else {
            panic!("expected list");
        };
        assert!(json);
        assert_eq!(format, MarketplaceListFormat::Text);

        let PluginCommand::Marketplace(mp) =
            parse(&["marketplace", "list", "--format", "text"]).expect("format text")
        else {
            panic!("expected marketplace");
        };
        let MarketplaceCommand::List { json, format } = mp.command else {
            panic!("expected list");
        };
        assert!(!json);
        assert_eq!(format, MarketplaceListFormat::Text);

        let both = parse(&["marketplace", "list", "--json", "--format", "json"]).unwrap_err();
        assert_eq!(
            both.kind(),
            clap::error::ErrorKind::ArgumentConflict,
            "{both}"
        );
        let yaml = parse(&["marketplace", "list", "--format", "yaml"]).unwrap_err();
        assert_eq!(yaml.kind(), clap::error::ErrorKind::InvalidValue, "{yaml}");
        let upper = parse(&["marketplace", "list", "--format", "JSON"]).unwrap_err();
        assert_eq!(
            upper.kind(),
            clap::error::ErrorKind::InvalidValue,
            "{upper}"
        );
    }

    #[test]
    fn marketplace_add_git_ref_parses_and_rejects_a_local_path() {
        use clap::Parser;
        #[derive(Parser)]
        struct Wrap {
            #[command(subcommand)]
            command: PluginCommand,
        }
        let wrap = Wrap::try_parse_from([
            "grok",
            "marketplace",
            "add",
            "user/repo",
            "--git-ref",
            "v1.2.3",
        ])
        .expect("git-ref parses");
        let PluginCommand::Marketplace(mp) = wrap.command else {
            panic!("expected marketplace");
        };
        let MarketplaceCommand::Add { url, git_ref, .. } = mp.command else {
            panic!("expected add");
        };
        assert_eq!(url, "user/repo");
        assert_eq!(git_ref.as_deref(), Some("v1.2.3"));

        let git = plugin::classify_marketplace_add_input("user/repo", Path::new("/work"));
        assert_eq!(
            marketplace_git_ref_pin(&git, Some(" v1.2.3 "), true)
                .unwrap()
                .as_deref(),
            Some("refs/heads/v1.2.3")
        );
        let sha = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(
            marketplace_git_ref_pin(&git, Some(sha), true).unwrap().as_deref(),
            Some(sha)
        );
        assert_eq!(
            marketplace_git_ref_pin(&git, Some("refs/tags/v1"), true)
                .unwrap()
                .as_deref(),
            Some("refs/tags/v1")
        );
        let local = plugin::classify_marketplace_add_input("/tmp/plugins", Path::new("/work"));
        let err = marketplace_git_ref_pin(&local, Some("main"), false).unwrap_err();
        assert!(err.to_string().contains("local path"), "{err}");
        assert!(marketplace_git_ref_pin(&git, Some("  "), false).is_err());
        assert!(marketplace_git_ref_pin(&git, Some("--bad"), true).is_err());
        assert!(marketplace_git_ref_pin(&git, None, false).unwrap().is_none());
    }

    #[test]
    fn marketplace_add_failure_is_not_prefixed_with_error() {
        let err = finish_marketplace_add(Err(
            "No installable plugins found in /tmp/empty\nRe-run with --force to add it anyway."
                .to_string(),
        ))
        .unwrap_err();
        assert!(marketplace_failure_already_reported(&err));
        assert!(!marketplace_failure_already_reported(
            &anyhow::anyhow!("URL cannot be empty.")
        ));
    }

    /// `marketplace add` lists installable plugins, refuses an empty source without
    /// writing config, and `--force` saves without reading.
    #[test]
    fn marketplace_add_lists_plugins_and_refuses_an_empty_source() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let cache = root.path().join("cache");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&cache).unwrap();

        let with_mp = root.path().join("with-mp");
        std::fs::create_dir_all(with_mp.join("plugins/alpha")).unwrap();
        std::fs::create_dir_all(with_mp.join("plugins/beta")).unwrap();
        std::fs::create_dir_all(with_mp.join("plugins/.hidden")).unwrap();
        std::fs::write(with_mp.join("plugins/notdir"), "file").unwrap();
        std::fs::write(with_mp.join("README"), "file").unwrap();

        let added = marketplace_add_report(
            &home,
            &cache,
            &[],
            with_mp.to_str().unwrap(),
            false,
            None,
        )
        .expect("plugins present");
        assert_eq!(added.stderr, "");
        assert_eq!(
            added.stdout,
            "✓ Added marketplace with-mp (2 plugins)\n  alpha\n  beta\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );
        let config_path = home.join(xai_grok_config::USER_CONFIG_FILENAME);
        let config = std::fs::read_to_string(&config_path).unwrap();
        assert!(config.contains("name = \"with-mp\""), "{config}");
        assert!(
            config.contains(&format!("path = \"{}\"", with_mp.display())),
            "{config}"
        );

        let empty = root.path().join("empty-mp");
        std::fs::create_dir_all(&empty).unwrap();
        let before = std::fs::read_to_string(&config_path).unwrap();
        let err = marketplace_add_report(&home, &cache, &[], empty.to_str().unwrap(), false, None)
            .unwrap_err();
        assert_eq!(
            err,
            format!(
                "No installable plugins found in {}\nRe-run with --force to add it anyway.",
                empty.display()
            )
        );
        assert_eq!(std::fs::read_to_string(&config_path).unwrap(), before);

        let forced = marketplace_add_report(&home, &cache, &[], empty.to_str().unwrap(), true, None)
            .expect("force skips the read");
        assert_eq!(forced.stderr, "");
        assert_eq!(
            forced.stdout,
            "✓ Added marketplace empty-mp\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );
        let forced_config = std::fs::read_to_string(&config_path).unwrap();
        assert!(
            forced_config.contains(&format!("path = \"{}\"", empty.display())),
            "{forced_config}"
        );

        let named = root.path().join("named");
        std::fs::create_dir_all(named.join("plugins/dirname")).unwrap();
        std::fs::write(
            named.join("plugins/dirname/plugin.json"),
            r#"{"name":"from-manifest"}"#,
        )
        .unwrap();
        let manifest = marketplace_add_report(
            &home,
            &cache,
            &[],
            named.to_str().unwrap(),
            false,
            None,
        )
        .expect("manifest name");
        assert_eq!(
            manifest.stdout,
            "✓ Added marketplace named (1 plugin)\n  from-manifest\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );

        let indexed = root.path().join("idx");
        std::fs::create_dir_all(indexed.join("plugins/onlydir")).unwrap();
        std::fs::create_dir_all(indexed.join("plugins/extra")).unwrap();
        std::fs::create_dir_all(indexed.join(".grok-plugin")).unwrap();
        std::fs::write(
            indexed.join(".grok-plugin/marketplace.json"),
            r#"{"name":"idx","plugins":[{"name":"indexed","source":"./plugins/onlydir"}]}"#,
        )
        .unwrap();
        let index_add = marketplace_add_report(
            &home,
            &cache,
            &[],
            indexed.to_str().unwrap(),
            false,
            None,
        )
        .expect("index selects plugins");
        assert_eq!(
            index_add.stdout,
            "✓ Added marketplace idx (1 plugin)\n  onlydir\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );

        let existing = xai_grok_plugin_marketplace::MarketplaceSource {
            name: "with-mp".into(),
            kind: SourceKind::Local {
                path: with_mp.clone(),
            },
        };
        let dup = marketplace_add_report(
            &home,
            &cache,
            &[existing],
            with_mp.to_str().unwrap(),
            false,
            None,
        )
        .unwrap_err();
        assert_eq!(
            dup,
            format!("Marketplace source already configured: {}", with_mp.display())
        );

        if std::process::Command::new("git")
            .arg("--version")
            .output()
            .ok()
            .filter(|out| out.status.success())
            .is_none()
        {
            panic!("git is required to read a marketplace repository");
        }

        let gitrepo = root.path().join("gitrepo");
        std::fs::create_dir_all(gitrepo.join("plugins/fromgit")).unwrap();
        std::fs::write(gitrepo.join("plugins/fromgit/keep"), "keep").unwrap();
        git_ok(&gitrepo, &["init", "-b", "main"]);
        git_ok(&gitrepo, &["config", "user.email", "test@example.com"]);
        git_ok(&gitrepo, &["config", "user.name", "Test User"]);
        git_ok(&gitrepo, &["add", "plugins"]);
        git_ok(&gitrepo, &["commit", "-m", "init"]);
        let git_url = format!("file://{}", gitrepo.display());
        let git_home = root.path().join("git-home");
        std::fs::create_dir_all(&git_home).unwrap();
        let git_add = marketplace_add_report(&git_home, &cache, &[], &git_url, false, None)
            .expect("git marketplace");
        assert_eq!(git_add.stderr, format!("Fetching plugins from {git_url}..."));
        assert_eq!(
            git_add.stdout,
            "✓ Added marketplace gitrepo (1 plugin)\n  fromgit\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );
        let git_config =
            std::fs::read_to_string(git_home.join(xai_grok_config::USER_CONFIG_FILENAME)).unwrap();
        assert!(git_config.contains(&format!("git = \"{git_url}\"")), "{git_config}");
        assert!(!git_config.contains("branch"), "{git_config}");

        let empty_git = root.path().join("emptygit");
        std::fs::create_dir_all(&empty_git).unwrap();
        std::fs::write(empty_git.join("README"), "x").unwrap();
        git_ok(&empty_git, &["init", "-b", "main"]);
        git_ok(&empty_git, &["config", "user.email", "test@example.com"]);
        git_ok(&empty_git, &["config", "user.name", "Test User"]);
        git_ok(&empty_git, &["add", "README"]);
        git_ok(&empty_git, &["commit", "-m", "init"]);
        let empty_url = format!("file://{}", empty_git.display());
        let empty_before = git_config;
        let empty_err =
            marketplace_add_report(&git_home, &cache, &[], &empty_url, false, None).unwrap_err();
        assert_eq!(
            empty_err,
            format!(
                "Fetching plugins from {empty_url}...\nNo installable plugins found in {empty_url}\nRe-run with --force to add it anyway."
            )
        );
        assert_eq!(
            std::fs::read_to_string(git_home.join(xai_grok_config::USER_CONFIG_FILENAME)).unwrap(),
            empty_before
        );

        let missing = root.path().join("no-such-repo");
        let missing_url = format!("file://{}", missing.display());
        let missing_err =
            marketplace_add_report(&git_home, &cache, &[], &missing_url, false, None).unwrap_err();
        assert!(
            missing_err.starts_with(&format!(
                "Fetching plugins from {missing_url}...\ngit clone failed:"
            )),
            "{missing_err}"
        );
        assert!(
            missing_err.contains("does not appear to be a git repository"),
            "{missing_err}"
        );
        assert!(
            missing_err.ends_with(&format!(
                "Not adding \"{missing_url}\": the git repository there could not be fetched. Re-run with --force to add it anyway (e.g. a host only reachable on VPN)."
            )),
            "{missing_err}"
        );
        assert_eq!(
            std::fs::read_to_string(git_home.join(xai_grok_config::USER_CONFIG_FILENAME)).unwrap(),
            empty_before
        );

        let forced_missing =
            marketplace_add_report(&git_home, &cache, &[], &missing_url, true, None)
                .expect("force does not fetch");
        assert_eq!(forced_missing.stderr, "");
        assert_eq!(
            forced_missing.stdout,
            "✓ Added marketplace no-such-repo\nTip: use /plugins in interactive mode to install plugins from this marketplace.\n"
        );
        let forced_git =
            std::fs::read_to_string(git_home.join(xai_grok_config::USER_CONFIG_FILENAME)).unwrap();
        assert!(
            forced_git.contains(&format!("git = \"{missing_url}\"")),
            "{forced_git}"
        );
    }

    #[test]
    fn marketplace_add_refuses_a_pin_the_remote_checked_out_as_another_commit() {
        let root = tempfile::tempdir().expect("temp dir");
        let repo = root.path().join("repo");
        std::fs::create_dir_all(repo.join("plugins/one")).unwrap();
        std::fs::write(repo.join("plugins/one/keep"), "k").unwrap();
        git_ok(&repo, &["init", "-b", "main"]);
        git_ok(&repo, &["config", "user.email", "test@example.com"]);
        git_ok(&repo, &["config", "user.name", "Test User"]);
        git_ok(&repo, &["add", "plugins"]);
        git_ok(&repo, &["commit", "-m", "init"]);
        git_ok(&repo, &["tag", "-a", "v1", "-m", "ann"]);
        let commit = git_stdout(&repo, &["rev-parse", "HEAD"]);
        let tag = git_stdout(&repo, &["rev-parse", "v1"]);
        assert_ne!(commit, tag);
        let url = format!("file://{}", repo.display());
        let cache = root.path().join("cache");

        let mismatch_home = root.path().join("mismatch-home");
        std::fs::create_dir_all(&mismatch_home).unwrap();
        let mismatch = marketplace_add_report(
            &mismatch_home,
            &cache,
            &[],
            &url,
            false,
            Some(&tag),
        )
        .unwrap_err();
        assert_eq!(
            mismatch,
            format!(
                "Fetching plugins from {url}...\nNot adding \"{url}\": the git repository there gave commit {commit} when asked for {tag}."
            )
        );
        assert!(!mismatch.contains("--force"), "{mismatch}");
        assert!(
            !mismatch_home
                .join(xai_grok_config::USER_CONFIG_FILENAME)
                .exists()
        );

        let ok_home = root.path().join("ok-home");
        std::fs::create_dir_all(&ok_home).unwrap();
        let added = marketplace_add_report(&ok_home, &cache, &[], &url, false, Some(&commit))
            .expect("the pinned commit itself is added");
        assert!(added.stdout.contains("✓ Added marketplace"), "{added:?}");
        assert!(!added.stderr.contains("gave commit"), "{}", added.stderr);

        let bad = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let bad_home = root.path().join("bad-home");
        std::fs::create_dir_all(&bad_home).unwrap();
        let missing = marketplace_add_report(&bad_home, &cache, &[], &url, false, Some(bad))
            .unwrap_err();
        assert!(missing.contains("--force"), "{missing}");
        assert!(!missing.contains("gave commit"), "{missing}");
    }

    fn git_stdout(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout)
            .expect("git stdout")
            .trim()
            .to_string()
    }

    fn git_ok(dir: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn find_removal_source_matches_by_name() {
        let sources = removal_fixture();
        let found = find_removal_source(&sources, "jira", Path::new("/")).unwrap();
        assert_eq!(found.name, "jira");
    }

    #[test]
    fn find_removal_source_matches_by_url_ignoring_git_suffix() {
        let sources = removal_fixture();
        let found = find_removal_source(
            &sources,
            "https://github.com/xai-org/plugin-marketplace",
            Path::new("/"),
        )
        .unwrap();
        assert_eq!(found.name, "official");
    }

    #[test]
    fn find_removal_source_matches_local_path() {
        let sources = removal_fixture();
        let found = find_removal_source(&sources, "/tmp/my-marketplace", Path::new("/")).unwrap();
        assert_eq!(found.name, "local");
    }

    #[test]
    fn find_removal_source_not_found_lists_names() {
        let sources = removal_fixture();
        let err = find_removal_source(&sources, "nope", Path::new("/")).unwrap_err();
        assert_eq!(
            err,
            "No marketplace matches \"nope\". Available: jira, official, local"
        );
        assert_eq!(
            no_marketplace_match("nope", &[]),
            "No marketplace matches \"nope\"."
        );
    }

    #[test]
    fn find_removal_source_duplicate_names_require_url() {
        let mut sources = removal_fixture();
        sources.push(MarketplaceSource {
            name: "jira".into(),
            kind: SourceKind::Git {
                url: "https://other.example.com/jira.git".into(),
                branch: None,
            },
        });
        let err = find_removal_source(&sources, "jira", Path::new("/")).unwrap_err();
        assert!(err.contains("Multiple sources are named \"jira\""), "{err}");
        assert!(
            err.contains("https://nova.example.com:4466/mcp/jira"),
            "{err}"
        );
        assert!(err.contains("https://other.example.com/jira.git"), "{err}");
    }

    #[test]
    fn trust_prompt_marketplace_has_no_error_framing() {
        let msg = trust_prompt(
            "\"sentry\" from marketplace \"xAI Official\"",
            "sentry@xai-org/plugin-marketplace",
        );
        assert!(
            msg.starts_with(
                "Installing \"sentry\" from marketplace \"xAI Official\" requires confirmation."
            ),
            "{msg}"
        );
        assert!(msg.contains("hooks, MCP servers, and skills"));
        assert!(msg.contains(
            "To proceed, re-run with --trust:\n  grok plugin install sentry@xai-org/plugin-marketplace --trust"
        ));
        assert!(!msg.contains("Error"));
        assert!(!msg.contains("Failed"));
        assert!(!msg.contains("Plugin source:"));
    }

    #[test]
    fn trust_prompt_git_and_local_subjects() {
        let git = trust_prompt("from git repo https://github.com/u/r", "u/r");
        assert!(
            git.starts_with(
                "Installing from git repo https://github.com/u/r requires confirmation."
            ),
            "{git}"
        );
        assert!(git.ends_with("  grok plugin install u/r --trust"), "{git}");
        let local = trust_prompt("from directory /tmp/p", "./p");
        assert!(
            local.starts_with("Installing from directory /tmp/p requires confirmation."),
            "{local}"
        );
    }

    #[test]
    fn marketplace_update_force_syncs_fresh_git_cache() {
        if !git_available() {
            eprintln!("skipping git-dependent test: git binary not available");
            return;
        }
        let remote = tempfile::tempdir().unwrap();
        init_remote_repo(remote.path());
        let cache_root = tempfile::tempdir().unwrap();
        let url = remote.path().to_string_lossy().to_string();
        let source = MarketplaceSource {
            name: "test-marketplace".into(),
            kind: SourceKind::Git {
                url: url.clone(),
                branch: Some("main".into()),
            },
        };

        let cache_dir = xai_grok_plugin_marketplace::git::sync_source_cache(
            &url,
            Some("main"),
            cache_root.path(),
        )
        .unwrap();
        let first_head = current_head(&cache_dir);
        add_commit(remote.path(), "second.txt", "second");

        let updated =
            marketplace_update_with_cache_root(&[source], None, cache_root.path(), Path::new("."));
        assert!(!updated.failed, "{}", updated.stderr);
        assert_eq!(
            updated.stdout,
            "✓ Updated marketplace test-marketplace: 1 plugin indexed\n"
        );
        assert_ne!(current_head(&cache_dir), first_head);
    }

    #[test]
    fn marketplace_list_and_update_print_one_line_results() {
        let with_mp = MarketplaceSource {
            name: "with-mp".into(),
            kind: SourceKind::Local {
                path: PathBuf::from("/tmp/with-mp"),
            },
        };
        let mp2 = MarketplaceSource {
            name: "mp2".into(),
            kind: SourceKind::Local {
                path: PathBuf::from("/tmp/mp2"),
            },
        };
        let gitrepo = MarketplaceSource {
            name: "gitrepo".into(),
            kind: SourceKind::Git {
                url: "file:///tmp/gitrepo".into(),
                branch: None,
            },
        };
        let listed = marketplace_list_text(&[with_mp.clone(), mp2.clone(), gitrepo.clone()]);
        assert_eq!(
            listed,
            "\
with-mp  local   /tmp/with-mp
mp2      local   /tmp/mp2
gitrepo  local   file:///tmp/gitrepo
"
        );
        assert_eq!(
            marketplace_list_text(&[]),
            "No marketplaces configured.\n"
        );
        let json = render_marketplace_list(&[with_mp.clone(), gitrepo.clone()], true).unwrap();
        assert_eq!(
            json,
            "\
[
  {
    \"name\": \"with-mp\",
    \"kind\": \"local\",
    \"source\": {
      \"path\": \"/tmp/with-mp\"
    },
    \"scope\": \"local\"
  },
  {
    \"name\": \"gitrepo\",
    \"kind\": \"git\",
    \"source\": {
      \"url\": \"file:///tmp/gitrepo\",
      \"branch\": null
    },
    \"gitUrl\": \"file:///tmp/gitrepo\",
    \"scope\": \"local\"
  }
]
"
        );
        assert_eq!(render_marketplace_list(&[], true).unwrap(), "[]\n");

        let root = tempfile::tempdir().unwrap();
        let plugins = root.path().join("with-mp");
        std::fs::create_dir_all(plugins.join("plugins/alpha")).unwrap();
        std::fs::create_dir_all(plugins.join("plugins/beta")).unwrap();
        let empty = root.path().join("empty-mp");
        std::fs::create_dir_all(&empty).unwrap();
        let cache = root.path().join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        let local_sources = [
            MarketplaceSource {
                name: "with-mp".into(),
                kind: SourceKind::Local { path: plugins },
            },
            MarketplaceSource {
                name: "empty-mp".into(),
                kind: SourceKind::Local { path: empty },
            },
        ];
        let mixed = marketplace_update_with_cache_root(&local_sources, None, &cache, Path::new("."));
        assert!(mixed.failed);
        assert_eq!(
            mixed.stdout,
            "✓ Updated marketplace with-mp: 2 plugins indexed\n"
        );
        assert_eq!(mixed.stderr, "empty-mp: no installable plugins found");
        let one =
            marketplace_update_with_cache_root(&local_sources, Some("with-mp"), &cache, Path::new("."));
        assert!(!one.failed);
        assert_eq!(
            one.stdout,
            "✓ Updated marketplace with-mp: 2 plugins indexed\n"
        );
        let missing =
            marketplace_update_with_cache_root(&local_sources, Some("nope"), &cache, Path::new("."));
        assert!(missing.failed);
        assert_eq!(
            missing.stderr,
            "No marketplace matches \"nope\". Available: with-mp, empty-mp"
        );
        let none = marketplace_update_with_cache_root(&[], None, &cache, Path::new("."));
        assert!(!none.failed);
        assert_eq!(none.stdout, "No marketplaces configured.\n");
        let none_named =
            marketplace_update_with_cache_root(&[], Some("nope"), &cache, Path::new("."));
        assert!(none_named.failed);
        assert_eq!(none_named.stderr, "No marketplace matches \"nope\".");

        if !git_available() {
            panic!("git is required to refresh a marketplace repository");
        }
        let gitrepo_path = root.path().join("gitrepo");
        std::fs::create_dir_all(gitrepo_path.join("plugins/fromgit")).unwrap();
        std::fs::write(gitrepo_path.join("plugins/fromgit/keep"), "keep").unwrap();
        run_git(&gitrepo_path, &["init", "-b", "main"]);
        run_git(&gitrepo_path, &["config", "user.email", "test@example.com"]);
        run_git(&gitrepo_path, &["config", "user.name", "Test User"]);
        run_git(&gitrepo_path, &["add", "plugins"]);
        run_git(&gitrepo_path, &["commit", "-m", "init"]);
        let git_url = format!("file://{}", gitrepo_path.display());
        let missing_url = format!("file://{}", root.path().join("missing-repo").display());
        let git_sources = [
            MarketplaceSource {
                name: "gitrepo".into(),
                kind: SourceKind::Git {
                    url: git_url,
                    branch: None,
                },
            },
            MarketplaceSource {
                name: "missing-repo".into(),
                kind: SourceKind::Git {
                    url: missing_url,
                    branch: None,
                },
            },
        ];
        let git_update =
            marketplace_update_with_cache_root(&git_sources, None, &cache, Path::new("."));
        assert!(git_update.failed, "{}", git_update.stderr);
        assert_eq!(
            git_update.stdout,
            "✓ Updated marketplace gitrepo: 1 plugin indexed\n"
        );
        assert!(
            git_update
                .stderr
                .starts_with("missing-repo: git clone failed:"),
            "{}",
            git_update.stderr
        );
        assert!(
            git_update
                .stderr
                .contains("does not appear to be a git repository"),
            "{}",
            git_update.stderr
        );
        let plugin_path = match &local_sources[0].kind {
            SourceKind::Local { path } => path.clone(),
            SourceKind::Git { .. } => panic!("with-mp is a local source"),
        };
        let path_arg = plugin_path.display().to_string();
        let by_path = marketplace_update_with_cache_root(
            &local_sources,
            Some(&path_arg),
            &cache,
            Path::new("."),
        );
        assert!(!by_path.failed, "{}", by_path.stderr);
        assert_eq!(
            by_path.stdout,
            "✓ Updated marketplace with-mp: 2 plugins indexed\n"
        );
        let parent = plugin_path.parent().expect("plugin dir has a parent");
        let relative_arg = format!(
            "./{}",
            plugin_path.file_name().unwrap().to_string_lossy()
        );
        let relative = marketplace_update_with_cache_root(
            &local_sources,
            Some(&relative_arg),
            &cache,
            parent,
        );
        assert!(!relative.failed, "{}", relative.stderr);
        assert_eq!(relative.stdout, by_path.stdout);
        let url_arg = git_sources[0].identity();
        let by_url = marketplace_update_with_cache_root(
            &git_sources,
            Some(&url_arg),
            &cache,
            Path::new("."),
        );
        assert!(!by_url.failed, "{}", by_url.stderr);
        assert_eq!(
            by_url.stdout,
            "✓ Updated marketplace gitrepo: 1 plugin indexed\n"
        );

        let emitted = emit_marketplace_text(MarketplaceCliText {
            stdout: String::new(),
            stderr: "empty-mp: no installable plugins found".to_string(),
            failed: true,
        })
        .unwrap_err();
        assert!(marketplace_failure_already_reported(&emitted));
    }

    fn init_remote_repo(path: &Path) {
        run_git(path, &["init", "--initial-branch", "main"]);
        run_git(path, &["config", "user.email", "test@example.com"]);
        run_git(path, &["config", "user.name", "Test User"]);
        std::fs::create_dir_all(path.join("plugins/demo")).unwrap();
        std::fs::write(path.join("plugins/demo/keep"), "keep").unwrap();
        add_commit(path, "plugins/demo/keep", "keep");
        add_commit(path, "file.txt", "initial");
    }

    fn add_commit(repo: &Path, file: &str, contents: &str) {
        std::fs::write(repo.join(file), contents).unwrap();
        run_git(repo, &["add", file]);
        run_git(repo, &["commit", "-m", file]);
    }

    fn current_head(repo: &Path) -> String {
        let output = xai_grok_plugin_marketplace::git::git_command()
            .current_dir(repo)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    fn git_available() -> bool {
        let git_bin = std::env::var("GIT_BIN_PATH").unwrap_or_else(|_| "git".to_string());
        std::process::Command::new(git_bin)
            .arg("--version")
            .stdin(std::process::Stdio::null())
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn run_git(dir: &Path, args: &[&str]) {
        let git_bin = std::env::var("GIT_BIN_PATH").unwrap_or_else(|_| "git".to_string());
        let output = std::process::Command::new(git_bin)
            .current_dir(dir)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ASKPASS", "")
            .env("GIT_LFS_SKIP_SMUDGE", "1")
            .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
