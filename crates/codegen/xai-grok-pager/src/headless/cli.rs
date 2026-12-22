//! Headless CLI parsing: output format, prompt sources, permission rules, and agent args.

use std::path::{Path, PathBuf};

use agent_client_protocol as acp;
use clap::ValueEnum;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    #[default]
    Plain,
    Json,
    /// NDJSON: one ACP session update per line, the agent's native format.
    #[value(name = "streaming-json")]
    StreamingJson,
    /// NDJSON in the Anthropic Messages API wire format.
    #[value(name = "streaming-messages-json")]
    StreamingMessagesJson,
    /// Compact NDJSON event stream: init, the user prompt, assistant text, tool calls, and a result.
    #[value(name = "stream-json")]
    StreamJson,
}

pub fn parse_json_schema(input: &str) -> anyhow::Result<serde_json::Value> {
    let schema: serde_json::Value = serde_json::from_str(input)
        .map_err(|e| anyhow::anyhow!("--json-schema: invalid JSON: {e}"))?;
    if !schema.is_object() {
        anyhow::bail!("--json-schema: must be a JSON object describing a JSON Schema");
    }
    Ok(schema)
}

#[derive(Debug, Clone)]
pub enum HeadlessPrompt {
    Text(String),
    Blocks(Vec<acp::ContentBlock>),
}

impl HeadlessPrompt {
    /// Build from mutually-exclusive CLI prompt args. `None` means interactive mode.
    pub fn from_args(
        single: Option<&str>,
        prompt_json: Option<&str>,
        prompt_file: Option<&Path>,
    ) -> anyhow::Result<Option<Self>> {
        if let Some(text) = single {
            Self::from_text(text)
                .map(Some)
                .map_err(|e| anyhow::anyhow!("--single: {e}"))
        } else if let Some(json_str) = prompt_json {
            Self::from_json(json_str)
                .map(Some)
                .map_err(|e| anyhow::anyhow!("--prompt-json: {e}"))
        } else if let Some(path) = prompt_file {
            Self::from_file(path).map(Some)
        } else {
            Ok(None)
        }
    }

    /// Explicit `-p` / `--prompt-json` / `--prompt-file` win. A positional prompt with no terminal is the headless prompt, so `grok "text"` prints a reply instead of opening the TUI. Otherwise a non-terminal stdin is the prompt, so a pipe does not open the UI.
    pub fn from_args_or_stdin(
        single: Option<&str>,
        prompt_json: Option<&str>,
        prompt_file: Option<&Path>,
        stdin_is_terminal: bool,
        positional: Option<&str>,
        read_stdin: impl FnOnce() -> std::io::Result<String>,
    ) -> anyhow::Result<Option<Self>> {
        if single.is_some_and(|text| text.trim().is_empty()) {
            let text = read_stdin()
                .map_err(|e| anyhow::anyhow!("failed to read prompt from stdin: {e}"))?;
            return Self::from_text(&text)
                .map(Some)
                .map_err(|e| anyhow::anyhow!("stdin: {e}"));
        }
        if let Some(prompt) = Self::from_args(single, prompt_json, prompt_file)? {
            return Ok(Some(prompt));
        }
        // A TTY still seeds the interactive session from the positional words.
        if !stdin_is_terminal {
            if let Some(text) = positional.filter(|text| !text.trim().is_empty()) {
                return Self::from_text(text)
                    .map(Some)
                    .map_err(|e| anyhow::anyhow!("prompt: {e}"));
            }
        }
        if stdin_is_terminal {
            return Ok(None);
        }
        let text =
            read_stdin().map_err(|e| anyhow::anyhow!("failed to read prompt from stdin: {e}"))?;
        Self::from_text(&text)
            .map(Some)
            .map_err(|e| anyhow::anyhow!("stdin: {e}"))
    }

    /// `.json` files are parsed as content blocks, everything else as text.
    pub fn from_file(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("Failed to read '{}': {e}", path.display()))?;

        let context = |e| anyhow::anyhow!("'{}': {e}", path.display());
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            Self::from_json(&content).map_err(context)
        } else {
            Self::from_text(&content).map_err(context)
        }
    }

    fn from_text(text: &str) -> anyhow::Result<Self> {
        let trimmed = without_leading_bom(text).trim();
        if trimmed.is_empty() {
            anyhow::bail!("prompt is empty");
        }
        Ok(Self::Text(trimmed.to_string()))
    }

    fn from_json(json_str: &str) -> anyhow::Result<Self> {
        let blocks = parse_prompt_json(without_leading_bom(json_str))?;
        Ok(Self::Blocks(blocks))
    }

    /// Text blocks echoed on the `stream-json` user line. Image blocks are not text.
    pub(crate) fn echoed_text_blocks(&self) -> Vec<String> {
        match self {
            Self::Text(text) => vec![text.clone()],
            Self::Blocks(blocks) => blocks
                .iter()
                .filter_map(|block| match block {
                    acp::ContentBlock::Text(text) => Some(text.text.clone()),
                    _ => None,
                })
                .collect(),
        }
    }

    pub fn into_content_blocks(self) -> Vec<acp::ContentBlock> {
        match self {
            Self::Text(text) => vec![acp::ContentBlock::Text(acp::TextContent::new(text))],
            Self::Blocks(blocks) => blocks,
        }
    }

    /// Append image files to a headless prompt. `-p`, `--prompt-file`, `--prompt-json`, and a pipe all use this.
    pub fn with_image_files(self, paths: &[PathBuf]) -> anyhow::Result<Self> {
        if paths.is_empty() {
            return Ok(self);
        }
        let mut blocks = self.into_content_blocks();
        for path in paths {
            blocks.push(acp::ContentBlock::Image(load_prompt_image(path)?));
        }
        Ok(Self::Blocks(blocks))
    }
}

/// Attach `--image` files when a headless prompt exists. Images without a prompt are an error.
pub fn headless_prompt_with_images(
    prompt: Option<HeadlessPrompt>,
    images: &[PathBuf],
) -> anyhow::Result<Option<HeadlessPrompt>> {
    match (prompt, images.is_empty()) {
        (Some(prompt), true) => Ok(Some(prompt)),
        (Some(prompt), false) => Ok(Some(prompt.with_image_files(images)?)),
        (None, true) => Ok(None),
        (None, false) => anyhow::bail!(
            "--image needs a headless prompt (`-p`, `--prompt-file`, `--prompt-json`, or a pipe)"
        ),
    }
}

fn load_prompt_image(path: &Path) -> anyhow::Result<acp::ImageContent> {
    let bytes = std::fs::read(path)
        .map_err(|error| anyhow::anyhow!("--image {}: {error}", path.display()))?;
    if bytes.is_empty() {
        anyhow::bail!("--image {}: file is empty", path.display());
    }
    let mime = image_mime(path, &bytes).ok_or_else(|| {
        anyhow::anyhow!(
            "--image {}: not a png, jpeg, gif, or webp image",
            path.display()
        )
    })?;
    let data = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes);
    Ok(acp::ImageContent::new(data, mime).uri(format!("file://{}", path.display())))
}

fn image_mime(path: &Path, bytes: &[u8]) -> Option<&'static str> {
    image_mime_from_bytes(bytes).or_else(|| image_mime_from_extension(path))
}

fn image_mime_from_extension(path: &Path) -> Option<&'static str> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => Some("image/png"),
        Some("jpg" | "jpeg") => Some("image/jpeg"),
        Some("gif") => Some("image/gif"),
        Some("webp") => Some("image/webp"),
        _ => None,
    }
}

fn image_mime_from_bytes(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// A leading UTF-8 byte-order mark is an editor signature, not prompt text.
/// Leaving it in sends the mark to the model and makes a JSON prompt fail to parse.
fn without_leading_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Whether this launch runs a headless turn (`-p`, a prompt file, `--memory-flush`, or a pipe).
/// A subcommand is not headless unless it also carries a prompt or `--memory-flush`.
pub fn launch_is_headless(
    command_is_none: bool,
    has_explicit_prompt: bool,
    memory_flush: bool,
    stdin_is_terminal: bool,
) -> bool {
    has_explicit_prompt || memory_flush || (command_is_none && !stdin_is_terminal)
}

/// Headless `--resume` must name a session. A blank value is not a new session.
/// Interactive `grok --resume` with no value still means most recent (`headless: false`).
pub fn refuse_blank_headless_resume(headless: bool, resume: Option<&str>) -> anyhow::Result<()> {
    refuse_headless_resume(headless, resume, false)
}

/// Same as [`refuse_blank_headless_resume`]. `flag_follows_resume` is true when the
/// next argv token after `--resume`/`-r` is itself a flag, so the session id was
/// omitted rather than rejected.
pub fn refuse_headless_resume(
    headless: bool,
    resume: Option<&str>,
    flag_follows_resume: bool,
) -> anyhow::Result<()> {
    if headless && resume.is_some_and(|value| value.trim().is_empty()) {
        if flag_follows_resume && resume.is_some_and(|value| value.is_empty()) {
            anyhow::bail!(
                "--resume needs a session id or title before other flags. \
                 A flag after --resume is not the session: \
                 grok -p \"PROMPT\" --resume SESSION"
            );
        }
        anyhow::bail!("--resume requires a valid session ID.");
    }
    Ok(())
}

/// `--show-thinking` on a headless run. Plain and `stream-json` fail before the
/// session. `json`, `streaming-json`, and `streaming-messages-json` accept the flag.
/// The process printer adds the `Error:` prefix; this message does not.
pub fn refuse_show_thinking_without_json(
    show_thinking: bool,
    format: OutputFormat,
) -> anyhow::Result<()> {
    if !show_thinking {
        return Ok(());
    }
    match format {
        OutputFormat::Plain | OutputFormat::StreamJson => {
            anyhow::bail!("--show-thinking requires --output-format json");
        }
        OutputFormat::Json
        | OutputFormat::StreamingJson
        | OutputFormat::StreamingMessagesJson => Ok(()),
    }
}

/// `--stream-partial-output` on a headless run. Plain and `json` fail before the
/// session. `stream-json`, `streaming-json`, and `streaming-messages-json` accept it.
/// The process printer adds the `Error:` prefix; this message does not.
pub fn refuse_stream_partial_on_text_json(
    stream_partial_output: bool,
    format: OutputFormat,
) -> anyhow::Result<()> {
    if !stream_partial_output {
        return Ok(());
    }
    match format {
        OutputFormat::Plain | OutputFormat::Json => {
            anyhow::bail!("--stream-partial-output requires --output-format stream-json");
        }
        OutputFormat::StreamingJson
        | OutputFormat::StreamingMessagesJson
        | OutputFormat::StreamJson => Ok(()),
    }
}

/// Formats where `--stream-partial-output` is handled like `--include-partial-messages`.
/// `streaming-messages-json` emits partials. `streaming-json` prints that flag's ignore
/// warning. `stream-json` is not included, so accepting the flag there does not warn.
pub(crate) fn stream_partial_counts_as_include(format: OutputFormat) -> bool {
    matches!(
        format,
        OutputFormat::StreamingMessagesJson | OutputFormat::StreamingJson
    )
}

/// True when `--resume` or `-r` is immediately followed by another flag.
/// That flag is not the session id (`num_args = 0..=1` leaves the resume value empty).
pub fn flag_follows_resume_token(argv: &[&str]) -> bool {
    let mut args = argv.iter();
    while let Some(arg) = args.next() {
        if *arg == "--resume" || *arg == "-r" {
            return args.next().is_some_and(|next| {
                next.starts_with('-') && *next != "-" && !next.starts_with("--resume")
            });
        }
        if let Some(rest) = arg.strip_prefix("--resume=") {
            return rest.is_empty();
        }
    }
    false
}

/// Parse ACP content blocks from an array (`[...]`) or typed wrapper (`{"type":"acp","content":[...]}`).
fn parse_prompt_json(json_str: &str) -> anyhow::Result<Vec<acp::ContentBlock>> {
    let value: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| anyhow::anyhow!("Invalid JSON: {e}"))?;

    let blocks: Vec<acp::ContentBlock> = match value {
        serde_json::Value::Array(_) => serde_json::from_value(value)
            .map_err(|e| anyhow::anyhow!("Invalid ACP content blocks: {e}"))?,

        serde_json::Value::Object(ref map) => {
            let format_type = map.get("type").and_then(|v| v.as_str()).ok_or_else(|| {
                anyhow::anyhow!(
                    "JSON object must have a \"type\" field \
                         (e.g., {{\"type\": \"acp\", \"content\": [...]}})"
                )
            })?;
            let content = map
                .get("content")
                .ok_or_else(|| anyhow::anyhow!("JSON object must have a \"content\" field"))?;

            match format_type {
                "acp" => serde_json::from_value(content.clone()).map_err(|e| {
                    anyhow::anyhow!("Invalid ACP content blocks in \"content\": {e}")
                })?,
                other => anyhow::bail!(
                    "Unsupported prompt format type: \"{other}\". Supported types: \"acp\""
                ),
            }
        }

        _ => {
            anyhow::bail!("Expected JSON array or {{\"type\": \"...\", \"content\": [...]}} object")
        }
    };

    if blocks.is_empty() {
        anyhow::bail!("content blocks array is empty");
    }
    Ok(blocks)
}

/// Parse a comma-separated list into a vec, or None if empty.
pub(crate) fn parse_comma_list(s: Option<&str>) -> Option<Vec<String>> {
    s.and_then(|s| {
        let v: Vec<String> = s
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if v.is_empty() { None } else { Some(v) }
    })
}

pub fn parse_permission_rules_strict(
    allow: &[String],
    deny: &[String],
) -> anyhow::Result<Vec<xai_grok_workspace::permission::types::PermissionRule>> {
    let (rules, errors) = parse_permission_rules_inner(allow, deny);
    if !errors.is_empty() {
        let msgs: Vec<String> = errors
            .into_iter()
            .map(|(flag, rule, err)| format!("{flag} \"{rule}\": {err}"))
            .collect();
        anyhow::bail!("{}", msgs.join("; "));
    }
    Ok(rules)
}

pub fn parse_permission_rules_lenient(
    allow: &[String],
    deny: &[String],
) -> Vec<xai_grok_workspace::permission::types::PermissionRule> {
    let (rules, errors) = parse_permission_rules_inner(allow, deny);
    for (flag, rule, err) in errors {
        eprintln!("warning: {flag} \"{rule}\": {err}, skipping");
    }
    rules
}

/// Session lines for `--allow` and `--deny` values that did not parse.
/// Valid rules still apply. The session shows each rejected one.
pub fn invalid_permission_rule_notices(allow: &[String], deny: &[String]) -> Vec<String> {
    parse_permission_rules_inner(allow, deny)
        .1
        .into_iter()
        .map(|(flag, rule, err)| format!("Invalid {flag} rule \"{rule}\": {err}"))
        .collect()
}

std::thread_local! {
    static CLI_PERMISSION_NOTICES: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

pub fn remember_cli_permission_notices(notices: Vec<String>) {
    CLI_PERMISSION_NOTICES.with(|cell| *cell.borrow_mut() = notices);
}

pub fn cli_permission_notices() -> Vec<String> {
    CLI_PERMISSION_NOTICES.with(|cell| cell.borrow().clone())
}

// Deny before allow is cosmetic: the policy evaluator is order-independent (deny beats ask, ask beats allow)
pub(crate) fn parse_permission_rules_inner(
    allow: &[String],
    deny: &[String],
) -> (
    Vec<xai_grok_workspace::permission::types::PermissionRule>,
    Vec<(&'static str, String, String)>,
) {
    use xai_grok_workspace::permission::rules::parse_permission_rule;
    use xai_grok_workspace::permission::types::RuleAction;

    let mut rules = Vec::new();
    let mut errors = Vec::new();
    for rule_str in deny {
        match parse_permission_rule(rule_str, RuleAction::Deny) {
            Ok(rule) => rules.push(rule),
            Err(e) => errors.push(("--deny", rule_str.clone(), e.to_string())),
        }
    }
    for rule_str in allow {
        match parse_permission_rule(rule_str, RuleAction::Allow) {
            Ok(rule) => rules.push(rule),
            Err(e) => errors.push(("--allow", rule_str.clone(), e.to_string())),
        }
    }
    (rules, errors)
}

pub(crate) enum ResolvedAgent {
    FilePath(PathBuf),
    Name(String),
}

pub(crate) fn resolve_agent_arg(agent: &str) -> ResolvedAgent {
    let path = std::path::Path::new(agent);
    if path.exists() && path.is_file() {
        ResolvedAgent::FilePath(dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
    } else {
        ResolvedAgent::Name(agent.to_string())
    }
}

pub(crate) fn parse_cli_agents(
    json: &str,
) -> anyhow::Result<Vec<xai_grok_shell::agent::config::AgentDefinition>> {
    let map: std::collections::HashMap<String, serde_json::Value> =
        serde_json::from_str(json).map_err(|e| anyhow::anyhow!("--agents: invalid JSON: {e}"))?;
    let mut agents = Vec::with_capacity(map.len());
    for (name, mut value) in map {
        if let serde_json::Value::Object(ref mut obj) = value {
            if !obj.contains_key("promptBody")
                && let Some(prompt) = obj.remove("prompt")
            {
                obj.insert("promptBody".to_string(), prompt);
            }
            obj.entry("name".to_string())
                .or_insert_with(|| serde_json::Value::String(name.clone()));
            obj.entry("description".to_string())
                .or_insert_with(|| serde_json::Value::String(name.clone()));
        }
        let mut def = xai_grok_shell::agent::config::AgentDefinition::from_json(&value)
            .map_err(|e| anyhow::anyhow!("--agents: failed to parse '{name}': {e}"))?;
        def.name = name;
        agents.push(def);
    }
    Ok(agents)
}

#[cfg(test)]
mod tests {
    use super::HeadlessPrompt;
    use agent_client_protocol as acp;
    use std::cell::Cell;

    #[test]
    fn image_flag_attaches_files_to_a_headless_prompt() {
        let dir = tempfile::tempdir().expect("temp dir");
        let png = dir.path().join("shot.png");
        let jpeg = dir.path().join("notes.jpg");
        let text = dir.path().join("prompt.txt");
        let not_image = dir.path().join("notes.txt");
        std::fs::write(&png, b"\x89PNG\r\n\x1a\npayload").unwrap();
        std::fs::write(&jpeg, b"\xff\xd8\xff\xe0jpeg").unwrap();
        std::fs::write(&text, "look at these").unwrap();
        std::fs::write(&not_image, b"hello").unwrap();

        let from_flag = HeadlessPrompt::from_args(Some("look at these"), None, None)
            .unwrap()
            .unwrap()
            .with_image_files(&[png.clone(), jpeg.clone()])
            .expect("png and jpeg attach");
        let blocks = from_flag.into_content_blocks();
        let acp::ContentBlock::Text(text_block) = &blocks[0] else {
            panic!("text stays first");
        };
        assert_eq!(text_block.text, "look at these");
        let acp::ContentBlock::Image(png_image) = &blocks[1] else {
            panic!("png is the second block");
        };
        assert_eq!(png_image.mime_type, "image/png");
        let acp::ContentBlock::Image(jpeg_image) = &blocks[2] else {
            panic!("jpeg is the third block");
        };
        assert_eq!(jpeg_image.mime_type, "image/jpeg");
        let image = png_image;
        let decoded = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            image.data.as_str(),
        )
        .expect("image data is base64");
        assert_eq!(decoded, b"\x89PNG\r\n\x1a\npayload");

        let from_file = HeadlessPrompt::from_file(&text)
            .unwrap()
            .with_image_files(std::slice::from_ref(&png))
            .unwrap();
        assert_eq!(from_file.into_content_blocks().len(), 2);

        let missing = HeadlessPrompt::from_args(Some("look"), None, None)
            .unwrap()
            .unwrap()
            .with_image_files(&[dir.path().join("gone.png")])
            .expect_err("a missing file is an error");
        assert!(missing.to_string().contains("gone.png"), "{missing}");

        let refused = HeadlessPrompt::from_args(Some("look"), None, None)
            .unwrap()
            .unwrap()
            .with_image_files(&[not_image])
            .expect_err("a text file is not an image");
        assert!(refused.to_string().contains("not a png"), "{refused}");

        let err = super::headless_prompt_with_images(None, &[png]).expect_err("needs a prompt");
        assert!(err.to_string().contains("--image"), "{err}");
    }

    fn text_of(prompt: HeadlessPrompt) -> String {
        match prompt {
            HeadlessPrompt::Text(text) => text,
            HeadlessPrompt::Blocks(blocks) => panic!("expected text, got {blocks:?}"),
        }
    }

    #[test]
    fn piped_stdin_becomes_the_headless_prompt() {
        let reads = Cell::new(0);
        let prompt = HeadlessPrompt::from_args_or_stdin(None, None, None, false, None, || {
            reads.set(reads.get() + 1);
            Ok("  Explain this codebase\n".to_string())
        })
        .unwrap()
        .expect("piped stdin is a prompt");
        assert_eq!(reads.get(), 1);
        assert_eq!(text_of(prompt), "Explain this codebase");
    }

    #[test]
    fn a_terminal_without_a_prompt_stays_interactive() {
        let reads = Cell::new(0);
        let prompt = HeadlessPrompt::from_args_or_stdin(None, None, None, true, None, || {
            reads.set(reads.get() + 1);
            Ok("should not be read".into())
        })
        .unwrap();
        assert!(prompt.is_none(), "a terminal with no prompt opens the UI");
        assert_eq!(reads.get(), 0);
    }

    #[test]
    fn positional_prompt_without_a_terminal_is_headless_and_skips_stdin() {
        let reads = Cell::new(0);
        let prompt = HeadlessPrompt::from_args_or_stdin(
            None,
            None,
            None,
            false,
            Some("  fix the bug\n"),
            || {
                reads.set(reads.get() + 1);
                Ok("from the pipe".into())
            },
        )
        .unwrap()
        .expect("positional prompt is headless when there is no terminal");
        assert_eq!(reads.get(), 0, "the positional words are the prompt");
        assert_eq!(text_of(prompt), "fix the bug");
    }

    #[test]
    fn positional_prompt_on_a_terminal_stays_interactive() {
        let reads = Cell::new(0);
        let prompt = HeadlessPrompt::from_args_or_stdin(
            None,
            None,
            None,
            true,
            Some("fix the bug"),
            || {
                reads.set(reads.get() + 1);
                Ok("from stdin".into())
            },
        )
        .unwrap();
        assert!(prompt.is_none(), "a terminal still opens the TUI");
        assert_eq!(reads.get(), 0);
    }

    #[test]
    fn an_explicit_flag_wins_over_a_positional_prompt() {
        let prompt = HeadlessPrompt::from_args_or_stdin(
            Some("from the flag"),
            None,
            None,
            false,
            Some("from the position"),
            || Ok("from stdin".into()),
        )
        .unwrap()
        .expect("flag prompt");
        assert_eq!(text_of(prompt), "from the flag");
    }

    #[test]
    fn bare_p_reads_stdin_even_on_a_terminal() {
        let prompt = HeadlessPrompt::from_args_or_stdin(Some(""), None, None, true, None, || {
            Ok("from stdin\n".into())
        })
        .unwrap()
        .expect("bare -p reads stdin");
        assert_eq!(text_of(prompt), "from stdin");
    }

    #[test]
    fn an_explicit_prompt_wins_over_the_pipe() {
        let reads = Cell::new(0);
        let prompt =
            HeadlessPrompt::from_args_or_stdin(Some("from the flag"), None, None, false, None, || {
                reads.set(reads.get() + 1);
                Ok("from the pipe".into())
            })
            .unwrap()
            .expect("flag prompt");
        assert_eq!(reads.get(), 0, "an explicit prompt must not read stdin");
        assert_eq!(text_of(prompt), "from the flag");
    }

    #[test]
    fn p_resume_flag_before_another_flag_names_the_session() {
        let argv = ["grok", "-p", "hello", "--resume", "--model", "m"];
        assert!(super::flag_follows_resume_token(&argv));
        let err = super::refuse_headless_resume(true, Some(""), true)
            .expect_err("a following flag is not a session id");
        let message = err.to_string();
        assert!(message.contains("before other flags"), "{message}");
        assert!(message.contains("not the session"), "{message}");
        assert!(!message.contains("valid session ID"), "{message}");
        assert!(
            super::refuse_headless_resume(true, Some("sess"), true).is_ok(),
            "a real id still resumes"
        );
    }

    #[test]
    fn p_resume_flag_blank_without_a_follower_stays() {
        let argv = ["grok", "-p", "hello", "--resume"];
        assert!(!super::flag_follows_resume_token(&argv));
        let err = super::refuse_blank_headless_resume(true, Some(""))
            .expect_err("an omitted id is still refused");
        assert!(err.to_string().contains("valid session ID"), "{err}");
        assert!(!super::flag_follows_resume_token(&[
            "grok", "-p", "hello", "--model", "m", "--resume"
        ]));
    }

    #[test]
    fn headless_resume_rejects_a_blank_session_id() {
        let missing = super::refuse_blank_headless_resume(true, Some(""))
            .expect_err("an empty --resume is not a session");
        assert!(
            missing.to_string().contains("valid session ID"),
            "{missing}"
        );
        let blank = super::refuse_blank_headless_resume(true, Some(" \n"))
            .expect_err("whitespace is empty");
        assert!(blank.to_string().contains("valid session ID"), "{blank}");
        assert!(super::refuse_blank_headless_resume(true, Some("abc-123")).is_ok());
        assert!(super::refuse_blank_headless_resume(true, None).is_ok());
        assert!(
            super::refuse_blank_headless_resume(false, Some("")).is_ok(),
            "interactive --resume with no value still means most recent"
        );
    }

    #[test]
    fn a_pipe_is_headless_and_a_subcommand_without_a_prompt_is_not() {
        assert!(super::launch_is_headless(true, false, false, false));
        assert!(!super::launch_is_headless(true, false, false, true));
        assert!(super::launch_is_headless(true, true, false, true));
        assert!(super::launch_is_headless(false, false, true, true));
        assert!(!super::launch_is_headless(false, false, false, false));
    }

    #[test]
    fn an_empty_pipe_is_an_error_and_does_not_open_the_ui() {
        let err = HeadlessPrompt::from_args_or_stdin(None, None, None, false, None, || Ok(" \n".into()))
            .expect_err("empty stdin is not an interactive session");
        let msg = format!("{err:#}");
        assert!(msg.contains("empty"), "{msg}");
    }

    fn block_text(prompt: HeadlessPrompt) -> String {
        let HeadlessPrompt::Blocks(blocks) = prompt else {
            panic!("expected content blocks, got {prompt:?}");
        };
        let Some(acp::ContentBlock::Text(block)) = blocks.first() else {
            panic!("expected a text block, got {blocks:?}");
        };
        block.text.clone()
    }

    #[test]
    fn leading_byte_order_mark_is_not_sent_as_text() {
        let prompt = HeadlessPrompt::from_args(Some("\u{feff}Explain this"), None, None)
            .unwrap()
            .expect("prompt");
        let text = text_of(prompt);
        assert_eq!(text, "Explain this");
        assert!(!text.contains('\u{feff}'));

        let piped = HeadlessPrompt::from_args_or_stdin(None, None, None, false, None, || {
            Ok("\u{feff}  from stdin\n".into())
        })
        .unwrap()
        .expect("piped prompt");
        assert_eq!(text_of(piped), "from stdin");

        let kept = HeadlessPrompt::from_args(Some("keep \u{feff} this"), None, None)
            .unwrap()
            .expect("interior mark stays");
        assert_eq!(text_of(kept), "keep \u{feff} this");

        let err = HeadlessPrompt::from_args(Some("\u{feff} \n"), None, None)
            .expect_err("a mark alone is still an empty prompt");
        assert!(format!("{err:#}").contains("empty"), "{err:#}");

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prompt.txt");
        std::fs::write(&path, "\u{feff}Explain this file\n").unwrap();
        let from_file = HeadlessPrompt::from_file(&path).expect("text file");
        assert_eq!(text_of(from_file), "Explain this file");
    }

    #[test]
    fn leading_byte_order_mark_does_not_break_json_prompts() {
        let inline =
            "\u{feff}{\"type\":\"acp\",\"content\":[{\"type\":\"text\",\"text\":\"hello\"}]}";
        let prompt = HeadlessPrompt::from_args(None, Some(inline), None)
            .expect("prompt-json with a mark parses")
            .expect("prompt");
        assert_eq!(block_text(prompt), "hello");

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prompt.json");
        std::fs::write(
            &path,
            "\u{feff}[{\"type\":\"text\",\"text\":\"from file\"}]\n",
        )
        .unwrap();
        let from_file = HeadlessPrompt::from_file(&path).expect("json file with a mark parses");
        assert_eq!(block_text(from_file), "from file");
    }

    #[test]
    fn stream_json_echoes_prompt_text() {
        let text = HeadlessPrompt::from_args(Some("Reply with the single word pong."), None, None)
            .unwrap()
            .expect("prompt");
        assert_eq!(
            text.echoed_text_blocks(),
            vec!["Reply with the single word pong.".to_string()]
        );

        let json = HeadlessPrompt::from_args(
            None,
            Some(r#"[{"type":"text","text":"one"},{"type":"text","text":"two"}]"#),
            None,
        )
        .unwrap()
        .expect("blocks");
        assert_eq!(
            json.echoed_text_blocks(),
            vec!["one".to_string(), "two".to_string()]
        );
    }

    #[test]
    fn show_thinking_refuses_plain_and_stream_json_before_a_session() {
        use clap::{CommandFactory, Parser};

        use crate::app::cli::PagerArgs;

        const REQUIRED: &str = "--show-thinking requires --output-format json";

        let plain = PagerArgs::try_parse_from(["grok", "-p", "ping", "--show-thinking"])
            .expect("the flag parses");
        assert!(plain.show_thinking);
        assert_eq!(plain.output_format, super::OutputFormat::Plain);
        assert!(plain.single.as_deref() == Some("ping"));
        let refused = super::refuse_show_thinking_without_json(plain.show_thinking, plain.output_format)
            .expect_err("plain headless refuses the flag");
        assert_eq!(format!("Error: {refused:#}"), format!("Error: {REQUIRED}"));

        let stream = PagerArgs::try_parse_from([
            "grok",
            "-p",
            "ping",
            "--show-thinking",
            "--output-format",
            "stream-json",
        ])
        .expect("stream-json parses");
        assert_eq!(stream.output_format, super::OutputFormat::StreamJson);
        let stream_err = super::refuse_show_thinking_without_json(
            stream.show_thinking,
            stream.output_format,
        )
        .expect_err("stream-json refuses the flag");
        assert_eq!(stream_err.to_string(), REQUIRED);

        for format_name in ["json", "streaming-json", "streaming-messages-json"] {
            let args = PagerArgs::try_parse_from([
                "grok",
                "-p",
                "ping",
                "--show-thinking",
                "--output-format",
                format_name,
            ])
            .unwrap_or_else(|err| panic!("{format_name} parses: {err}"));
            assert!(args.show_thinking);
            super::refuse_show_thinking_without_json(args.show_thinking, args.output_format)
                .unwrap_or_else(|err| panic!("{format_name} accepts the flag: {err}"));
        }

        let absent = PagerArgs::try_parse_from(["grok", "-p", "ping"]).expect("plain without the flag");
        assert!(!absent.show_thinking);
        super::refuse_show_thinking_without_json(absent.show_thinking, absent.output_format)
            .expect("an absent flag is allowed");
        super::refuse_show_thinking_without_json(false, super::OutputFormat::StreamJson)
            .expect("stream-json without the flag is allowed");

        let valued = PagerArgs::try_parse_from(["grok", "-p", "ping", "--show-thinking=true"]);
        let valued_err = valued.expect_err("the flag takes no value");
        let valued_text = valued_err.to_string();
        assert!(
            valued_text.contains("unexpected value") && valued_text.contains("show-thinking"),
            "{valued_text}"
        );

        let interactive = PagerArgs::try_parse_from(["grok", "--show-thinking"]).expect("interactive parses");
        assert!(interactive.show_thinking);
        assert!(interactive.single.is_none());

        let help = PagerArgs::command().render_long_help().to_string();
        assert!(
            !help.contains("--show-thinking"),
            "official help does not list the flag"
        );
    }

    #[test]
    fn stream_partial_output_refuses_plain_and_json_before_a_session() {
        use clap::{CommandFactory, Parser};

        use crate::app::cli::PagerArgs;

        const REQUIRED: &str = "--stream-partial-output requires --output-format stream-json";

        for (format_name, format) in [
            (None, super::OutputFormat::Plain),
            (Some("plain"), super::OutputFormat::Plain),
            (Some("json"), super::OutputFormat::Json),
        ] {
            let mut argv = vec!["grok", "-p", "ping", "--stream-partial-output"];
            if let Some(name) = format_name {
                argv.extend(["--output-format", name]);
            }
            let args = PagerArgs::try_parse_from(argv)
                .unwrap_or_else(|err| panic!("{format:?} parses: {err}"));
            assert!(args.stream_partial_output);
            assert!(!args.include_partial_messages);
            assert_eq!(args.output_format, format);
            let refused =
                super::refuse_stream_partial_on_text_json(args.stream_partial_output, args.output_format)
                    .expect_err("plain and json refuse the flag");
            assert_eq!(refused.to_string(), REQUIRED);
            assert_eq!(format!("Error: {refused:#}"), format!("Error: {REQUIRED}"));
            assert!(
                !super::stream_partial_counts_as_include(args.output_format),
                "{format:?} does not enable partials"
            );
        }

        for format_name in ["stream-json", "streaming-json", "streaming-messages-json"] {
            let args = PagerArgs::try_parse_from([
                "grok",
                "-p",
                "ping",
                "--stream-partial-output",
                "--output-format",
                format_name,
            ])
            .unwrap_or_else(|err| panic!("{format_name} parses: {err}"));
            assert!(args.stream_partial_output);
            super::refuse_stream_partial_on_text_json(args.stream_partial_output, args.output_format)
                .unwrap_or_else(|err| panic!("{format_name} accepts the flag: {err}"));
        }

        let stream = PagerArgs::try_parse_from([
            "grok",
            "-p",
            "ping",
            "--stream-partial-output",
            "--output-format",
            "stream-json",
        ])
        .expect("stream-json parses");
        assert!(!super::stream_partial_counts_as_include(stream.output_format));

        let streaming = PagerArgs::try_parse_from([
            "grok",
            "-p",
            "ping",
            "--stream-partial-output",
            "--output-format",
            "streaming-json",
        ])
        .expect("streaming-json parses");
        assert!(super::stream_partial_counts_as_include(streaming.output_format));

        let messages = PagerArgs::try_parse_from([
            "grok",
            "-p",
            "ping",
            "--stream-partial-output",
            "--output-format",
            "streaming-messages-json",
        ])
        .expect("streaming-messages-json parses");
        assert!(super::stream_partial_counts_as_include(messages.output_format));

        let absent = PagerArgs::try_parse_from(["grok", "-p", "ping"]).expect("plain without the flag");
        assert!(!absent.stream_partial_output);
        super::refuse_stream_partial_on_text_json(absent.stream_partial_output, absent.output_format)
            .expect("an absent flag is allowed");
        super::refuse_stream_partial_on_text_json(false, super::OutputFormat::Json)
            .expect("json without the flag is allowed");

        let include_only = PagerArgs::try_parse_from([
            "grok",
            "-p",
            "ping",
            "--include-partial-messages",
            "--output-format",
            "plain",
        ])
        .expect("include-partial parses");
        assert!(include_only.include_partial_messages);
        assert!(!include_only.stream_partial_output);
        super::refuse_stream_partial_on_text_json(
            include_only.stream_partial_output,
            include_only.output_format,
        )
        .expect("include-partial on plain still goes through the warning path");

        let valued =
            PagerArgs::try_parse_from(["grok", "-p", "ping", "--stream-partial-output=true"]);
        let valued_err = valued.expect_err("the flag takes no value");
        let valued_text = valued_err.to_string();
        assert!(
            valued_text.contains("unexpected value") && valued_text.contains("stream-partial-output"),
            "{valued_text}"
        );

        let help = PagerArgs::command().render_long_help().to_string();
        assert!(
            !help.contains("--stream-partial-output"),
            "official help does not list the flag"
        );
    }
}

pub(crate) fn apply_agent_flag(
    agent: &Option<String>,
    config: &mut xai_grok_shell::agent::config::Config,
) {
    if let Some(agent) = agent {
        match resolve_agent_arg(agent) {
            ResolvedAgent::FilePath(path) => config.agent_profile_path = Some(path),
            ResolvedAgent::Name(name) => config.agent.name = Some(name),
        }
    }
}
