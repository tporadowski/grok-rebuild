//! MCP server re-exports and shell-side wrappers for timeout override resolution.

pub use xai_grok_mcp::servers::{
    AcpServerEntry, AdmittedMcpServers, Generation, HttpConfig, InitClaimGuard,
    MCP_TOOL_NAME_DELIMITER, McpClient, McpClientTimeoutOverrides, McpConfigChange, McpConfigDiff,
    McpError, McpInitStrategy, McpMetaConfigMap, McpOauthDiscovery, McpServerMetaConfig,
    McpServerName, McpService, McpSpawnCtx, McpState, McpTool, McpToolRegistration,
    OauthInteractivity, Replacement, SharedMcpPool, SharedMcpState, Superseded,
    cli_login_is_signed_in, cli_login_needs_browser, mcp_server_name,
    mcp_target_str, mcp_transport_str, parse_mcp_meta_config, parse_mcp_tool_name,
    qualify_mcp_tool_name, sanitize_descriptor_segment, validate_tool_name,
};

use std::collections::HashMap;
use std::path::Path;

use agent_client_protocol as acp;
use xai_grok_mcp::oauth_config::{McpOAuthConfig, McpOAuthConfigMap};
use xai_grok_mcp::servers as inner;

fn resolve_overrides(
    server_name: &str,
    cwd: Option<&Path>,
) -> Option<inner::McpClientTimeoutOverrides> {
    let config = match cwd {
        Some(cwd) => crate::util::config::get_mcp_server_config_with_project(server_name, cwd),
        None => crate::util::config::get_mcp_server_config(server_name),
    };
    // Fall back to the globally-resolved startup timeout
    // Servers without a per-server `startup_timeout_sec` (e.g. `~/.claude.json` imports) still get it.
    let global_startup = crate::util::config::resolved_mcp_startup_timeout_secs();
    Some(inner::McpClientTimeoutOverrides {
        startup_timeout_sec: config
            .as_ref()
            .and_then(|c| c.startup_timeout_sec)
            .or(Some(global_startup)),
        tool_timeout_sec: config.as_ref().and_then(|c| c.tool_timeout_sec),
        tool_timeouts: config.as_ref().and_then(|c| c.tool_timeouts.clone()),
        expose_image_base64: config.as_ref().and_then(|c| c.expose_image_base64),
    })
}

pub(crate) fn build_config_resolved_event(
    configs: &[acp::McpServer],
    cwd: &Path,
) -> xai_grok_session_events::Event {
    let disabled: Vec<String> = crate::util::config::disabled_mcp_server_names(cwd)
        .into_iter()
        .collect();
    let servers = configs
        .iter()
        .map(|c| xai_grok_session_events::McpConfigServer {
            name: inner::mcp_server_name(c).to_string(),
            transport: inner::mcp_transport_str(c).to_string(),
            source:
                match crate::session::mcp_dispatcher::classify_source(inner::mcp_server_name(c)) {
                    crate::extensions::mcp::McpServerSource::Managed => "managed",
                    crate::extensions::mcp::McpServerSource::Local => "local",
                }
                .to_string(),
        })
        .collect();
    xai_grok_session_events::Event::McpConfigResolved { servers, disabled }
}

/// `Some` when this server cannot sign in through a browser.
pub fn browser_sign_in_error(name: &str, server: &acp::McpServer) -> Option<String> {
    match server {
        acp::McpServer::Http(_) | acp::McpServer::Sse(_) => None,
        _ => Some(format!(
            "MCP server '{name}' does not sign in through a browser"
        )),
    }
}

/// Sign in to the named HTTP MCP server in the browser.
pub async fn login_named_mcp_server(name: &str, cwd: &Path) -> Result<(), anyhow::Error> {
    let server = configured_mcp_server(name, cwd)?;
    if let Some(error) = browser_sign_in_error(name, &server) {
        anyhow::bail!(error);
    }
    let events = xai_grok_session_events::EventWriter::noop();
    let ctx = inner::McpSpawnCtx::standalone(&events)
        .with_oauth_discovery(inner::McpOauthDiscovery::Network);
    let client = start_mcp_server(server, Some(cwd), None, None, &ctx)
        .await
        .map_err(|error| anyhow::anyhow!("MCP server '{name}' failed to start sign-in: {error}"))?;
    finish_browser_login(&client, name).await
}

/// Finish `grok mcp login` for a client that has already started.
/// An OAuth manager with no access token is not signed in until the browser flow succeeds.
pub async fn finish_browser_login(
    client: &inner::McpClient,
    name: &str,
) -> Result<(), anyhow::Error> {
    if !client.sign_in_for_cli_login().await {
        anyhow::bail!("Authentication failed for MCP server '{name}'");
    }
    Ok(())
}

fn configured_mcp_server(name: &str, cwd: &Path) -> Result<acp::McpServer, anyhow::Error> {
    use crate::util::config::{
        McpEnabledFilter, load_mcp_preferences, load_mcp_server_configs_with_project,
        materialize_mcp_config,
    };

    let servers = load_mcp_server_configs_with_project(cwd);
    let Some((config, _)) = servers.get(name) else {
        anyhow::bail!(
            "No MCP server named '{name}'. Run `grok mcp list` to see configured servers."
        );
    };
    let preferences = load_mcp_preferences().file();
    materialize_mcp_config(
        name,
        config.clone(),
        &preferences,
        &crate::config::expand_env_vars_in_string,
        McpEnabledFilter::Ignore,
    )
    .ok_or_else(|| anyhow::anyhow!("MCP server '{name}' is not ready to connect"))
}

/// Connect to the named configured MCP server and return each tool with its argument names.
pub async fn list_named_mcp_server_tools(
    name: &str,
    cwd: &Path,
) -> Result<Vec<ListedMcpTool>, anyhow::Error> {
    let server = configured_mcp_server(name, cwd)?;
    list_mcp_server_tools(server, cwd)
        .await
        .map_err(|error| anyhow::anyhow!("MCP server '{name}' failed to list tools: {error}"))
}

/// Connect to one configured MCP server and return each tool with its argument names.
pub async fn list_mcp_server_tools(
    mcp_server: acp::McpServer,
    cwd: &Path,
) -> Result<Vec<ListedMcpTool>, inner::McpError> {
    use xai_grok_mcp::rmcp::model::PaginatedRequestParams;

    let events = xai_grok_session_events::EventWriter::noop();
    let ctx = inner::McpSpawnCtx::standalone(&events)
        .with_oauth_discovery(inner::McpOauthDiscovery::Network);
    let client = start_mcp_server(mcp_server, Some(cwd), None, None, &ctx).await?;
    let service = client.ensure_initialized().await?;
    let mut cursor = None;
    let mut tools = Vec::new();
    loop {
        let listed = service
            .list_tools(Some(
                PaginatedRequestParams::default().with_cursor(cursor.clone()),
            ))
            .await?;
        for tool in listed.tools {
            tools.push(ListedMcpTool {
                name: tool.name.to_string(),
                argument_names: argument_names(tool.input_schema.as_ref()),
            });
        }
        match listed.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    Ok(tools)
}

/// Argument names from a tool input schema, in property order.
pub fn argument_names(schema: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
    schema
        .get("properties")
        .and_then(|value| value.as_object())
        .map(|properties| properties.keys().cloned().collect())
        .unwrap_or_default()
}

/// One tool offered by an MCP server.
pub struct ListedMcpTool {
    pub name: String,
    pub argument_names: Vec<String>,
}

pub(crate) async fn start_mcp_server(
    mcp_server: acp::McpServer,
    cwd: Option<&Path>,
    meta_config: Option<&inner::McpServerMetaConfig>,
    byo_config: Option<&McpOAuthConfig>,
    ctx: &inner::McpSpawnCtx<'_>,
) -> Result<inner::McpClient, inner::McpError> {
    let overrides = resolve_overrides(inner::mcp_server_name(&mcp_server), cwd);
    inner::start_mcp_server(mcp_server, overrides.as_ref(), meta_config, byo_config, ctx).await
}

/// Config-declared servers (HTTP/stdio) are spawned lock-free via [`start_mcp_servers`].
/// SDK in-process servers are built under a brief lock via `McpState::build_pending_acp_clients`.
/// SDK clients never fail to build, so they enter as `Ok`.
pub(crate) async fn build_pending_clients(
    mcp_state: &tokio::sync::Mutex<inner::McpState>,
    configs_to_start: Vec<acp::McpServer>,
    cwd: Option<&Path>,
    meta_config_map: &inner::McpMetaConfigMap,
    oauth_config_map: &McpOAuthConfigMap,
    ctx: &inner::McpSpawnCtx<'_>,
) -> Vec<Result<inner::McpClient, inner::McpError>> {
    let mut results = start_mcp_servers(
        configs_to_start,
        cwd,
        meta_config_map,
        oauth_config_map,
        ctx,
    )
    .await;
    // Re-resolve SDK (ACP) config.toml overrides for THIS init, matching HTTP/stdio, so a mid-session config change applies on the next init
    // The overrides are resolved outside the lock (resolution reads config.toml), then handed to the pure, under-lock builder
    let acp_overrides: HashMap<String, inner::McpClientTimeoutOverrides> = {
        let names = mcp_state.lock().await.pending_acp_server_names();
        names
            .iter()
            .filter_map(|name| resolve_overrides(name, cwd).map(|o| (name.clone(), o)))
            .collect()
    };
    // Brief lock, no `.await` held: the SDK clients are built synchronously (pure).
    let acp_clients = mcp_state
        .lock()
        .await
        .build_pending_acp_clients(&acp_overrides);
    results.extend(acp_clients.into_iter().map(Ok));
    results
}

pub(crate) async fn start_mcp_servers(
    mcp_servers: Vec<acp::McpServer>,
    cwd: Option<&Path>,
    meta_config_map: &inner::McpMetaConfigMap,
    oauth_config_map: &McpOAuthConfigMap,
    ctx: &inner::McpSpawnCtx<'_>,
) -> Vec<Result<inner::McpClient, inner::McpError>> {
    let overrides_map: HashMap<String, inner::McpClientTimeoutOverrides> = mcp_servers
        .iter()
        .filter_map(|s| {
            let name = inner::mcp_server_name(s);
            resolve_overrides(name, cwd).map(|o| (name.to_string(), o))
        })
        .collect();
    inner::start_mcp_servers(
        mcp_servers,
        &overrides_map,
        meta_config_map,
        oauth_config_map,
        ctx,
    )
    .await
}
