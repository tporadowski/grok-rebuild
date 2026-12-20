//! The `stream-json` reducer.
//!
//! One NDJSON object per line: `system`/`init`, the echoed user prompt, assistant
//! text, `tool_call` started/completed, and a terminal `result`. This is not the
//! ACP `streaming-json` stream and not `streaming-messages-json`.

use std::collections::HashMap;

use agent_client_protocol as proto;
use serde_json::{Map, Value, json};
use xai_grok_shell::extensions::notification::PromptUsage;
use xai_grok_tools::types::output::{
    BackgroundTaskStarted, BashOutput, FileContent, ReadFileOutput, ToolOutput,
};

use super::{
    Reducer, SessionContext, StreamEvent, ToolCallEvent, ToolCallUpdateEvent, TurnEnd,
};

/// `stream-json`: the compact headless event stream.
pub(super) struct StreamJsonReducer {
    begun: bool,
    session_id: String,
    model: Option<String>,
    cwd: String,
    /// `--permission-mode` as typed. Absent stays `default`, including when yolo is on.
    permission_mode: Option<String>,
    api_key_auth: bool,
    user_texts: Vec<String>,
    pending_text: String,
    /// Assistant texts joined with nothing between them. That is the `result` string.
    result_text: String,
    open_tools: HashMap<String, OpenTool>,
    max_turns_hit: bool,
}

struct OpenTool {
    name: String,
    kind: Option<String>,
    arguments: String,
    started_at: u64,
    finished: bool,
}

impl StreamJsonReducer {
    pub(super) fn new() -> Self {
        Self {
            begun: false,
            session_id: String::new(),
            model: None,
            cwd: String::new(),
            permission_mode: None,
            api_key_auth: false,
            user_texts: Vec::new(),
            pending_text: String::new(),
            result_text: String::new(),
            open_tools: HashMap::new(),
            max_turns_hit: false,
        }
    }

    fn init_line(&self) -> Value {
        let mut line = Map::new();
        line.insert("type".into(), json!("system"));
        line.insert("subtype".into(), json!("init"));
        line.insert(
            "apiKeySource".into(),
            json!(if self.api_key_auth { "user" } else { "login" }),
        );
        line.insert("cwd".into(), json!(self.cwd));
        line.insert("session_id".into(), json!(self.session_id));
        if let Some(model) = &self.model {
            line.insert("model".into(), json!(model));
        }
        line.insert(
            "permissionMode".into(),
            json!(stream_permission_mode(self.permission_mode.as_deref())),
        );
        Value::Object(line)
    }

    fn user_line(&self) -> Value {
        let content: Vec<Value> = self
            .user_texts
            .iter()
            .map(|text| json!({"type": "text", "text": text}))
            .collect();
        json!({
            "type": "user",
            "message": {"role": "user", "content": content},
            "session_id": self.session_id,
        })
    }

    /// Flush buffered assistant text. `timestamp_ms` is set only when a tool call
    /// is what closed the message, and it is that tool's start time.
    fn flush_assistant(&mut self, timestamp_ms: Option<u64>) -> Option<Value> {
        let text = std::mem::take(&mut self.pending_text);
        if text.is_empty() {
            return None;
        }
        self.result_text.push_str(&text);
        let mut line = Map::new();
        line.insert("type".into(), json!("assistant"));
        line.insert(
            "message".into(),
            json!({
                "role": "assistant",
                "content": [{"type": "text", "text": text}],
            }),
        );
        line.insert("session_id".into(), json!(self.session_id));
        if let Some(stamp) = timestamp_ms {
            line.insert("timestamp_ms".into(), json!(stamp));
        }
        Some(Value::Object(line))
    }

    fn tool_line(
        &self,
        subtype: &str,
        call_id: &str,
        name: &str,
        kind: Option<&str>,
        arguments: &str,
        raw_output: Option<&Value>,
        content: &Value,
        failed: bool,
        started_at: u64,
        completed_at: Option<u64>,
    ) -> Value {
        let class = classify_tool(name, kind);
        let body = match class {
            ToolBody::Read => read_tool_call(arguments, raw_output, content, failed),
            ToolBody::Shell => shell_tool_call(arguments, raw_output, content, failed),
            ToolBody::Function => function_tool_call(name, arguments, raw_output, content),
        };
        let subtype = match class {
            ToolBody::Function => subtype,
            ToolBody::Read | ToolBody::Shell if completed_at.is_some() => "completed",
            ToolBody::Read | ToolBody::Shell => subtype,
        };
        let mut tool_call = Map::new();
        tool_call.insert(body.0.into(), body.1);
        tool_call.insert("startedAtMs".into(), json!(started_at.to_string()));
        if let Some(done) = completed_at {
            tool_call.insert("completedAtMs".into(), json!(done.to_string()));
        }
        json!({
            "type": "tool_call",
            "subtype": subtype,
            "call_id": call_id,
            "tool_call": tool_call,
            "session_id": self.session_id,
            "timestamp_ms": completed_at.unwrap_or(started_at),
        })
    }

    fn on_tool_call(&mut self, tc: ToolCallEvent) -> Vec<Value> {
        let now = now_ms();
        let mut out = Vec::new();
        if let Some(line) = self.flush_assistant(Some(now)) {
            out.push(line);
        }
        let arguments = arguments_json(&tc.raw_input);
        out.push(self.tool_line(
            "started",
            &tc.tool_call_id,
            &tc.tool_name,
            tc.tool_kind.as_deref(),
            &arguments,
            None,
            &Value::Null,
            false,
            now,
            None,
        ));
        self.open_tools.insert(
            tc.tool_call_id,
            OpenTool {
                name: tc.tool_name,
                kind: tc.tool_kind,
                arguments,
                started_at: now,
                finished: false,
            },
        );
        out
    }

    fn on_tool_update(&mut self, update: ToolCallUpdateEvent) -> Vec<Value> {
        let Some(subtype) = terminal_subtype(update.status) else {
            return Vec::new();
        };
        let now = now_ms();
        let known = self.open_tools.get(&update.tool_call_id).map(|tool| {
            (
                tool.finished,
                tool.name.clone(),
                tool.kind.clone(),
                tool.arguments.clone(),
                tool.started_at,
            )
        });
        if known.as_ref().is_some_and(|(finished, ..)| *finished) {
            return Vec::new();
        }
        let (name, kind, arguments, started_at) = match known {
            Some((_, name, kind, arguments, started_at)) => (name, kind, arguments, started_at),
            None => ("tool".to_string(), None, "{}".to_string(), now),
        };
        if let Some(tool) = self.open_tools.get_mut(&update.tool_call_id) {
            tool.finished = true;
        }
        let failed = update.status == Some(proto::ToolCallStatus::Failed);
        vec![self.tool_line(
            subtype,
            &update.tool_call_id,
            &name,
            kind.as_deref(),
            &arguments,
            Some(&update.raw_output),
            &update.content,
            failed,
            started_at,
            Some(now),
        )]
    }

    fn terminal_kind(&self, stop_reason: &str) -> (&'static str, bool) {
        if self.max_turns_hit {
            ("error_max_turns", true)
        } else if stop_reason == "cancelled" || stop_reason == "refusal" {
            ("error_during_execution", true)
        } else {
            ("success", false)
        }
    }

    fn result_line(
        &self,
        subtype: &str,
        is_error: bool,
        duration_ms: u64,
        usage: Option<&Value>,
        request_id: &str,
        error_message: Option<&str>,
    ) -> Value {
        let mut line = Map::new();
        line.insert("type".into(), json!("result"));
        line.insert("subtype".into(), json!(subtype));
        line.insert("duration_ms".into(), json!(duration_ms));
        line.insert(
            "duration_api_ms".into(),
            json!(duration_api_ms(usage, duration_ms)),
        );
        line.insert("is_error".into(), json!(is_error));
        line.insert("result".into(), json!(self.result_text));
        line.insert("session_id".into(), json!(self.session_id));
        if !request_id.is_empty() {
            line.insert("request_id".into(), json!(request_id));
        }
        if let Some(usage) = stream_usage(usage) {
            line.insert("usage".into(), usage);
        }
        if let Some(message) = error_message {
            line.insert("errors".into(), json!([message]));
        }
        Value::Object(line)
    }
}

impl Reducer for StreamJsonReducer {
    fn begin(&mut self, ctx: SessionContext) -> Vec<Value> {
        self.begun = true;
        self.session_id = ctx.session_id;
        self.model = ctx.model;
        self.cwd = ctx.cwd;
        self.permission_mode = ctx.cli_permission_mode;
        self.api_key_auth = ctx.api_key_auth;
        self.user_texts = ctx.user_texts;
        let mut lines = vec![self.init_line()];
        if !self.user_texts.is_empty() {
            lines.push(self.user_line());
        }
        lines
    }

    fn reduce(&mut self, event: StreamEvent) -> Vec<Value> {
        match event {
            StreamEvent::AgentMessage(text) => {
                self.pending_text.push_str(&text);
                Vec::new()
            }
            StreamEvent::ToolCall(tc) => self.on_tool_call(tc),
            StreamEvent::ToolCallUpdate(update) => self.on_tool_update(update),
            StreamEvent::AgentThought(_)
            | StreamEvent::Plan(_)
            | StreamEvent::AvailableCommands { .. }
            | StreamEvent::Lifecycle(_)
            | StreamEvent::ResponseStarted { .. }
            | StreamEvent::ReasoningCompleted { .. }
            | StreamEvent::ResponseCompleted { .. }
            | StreamEvent::TurnUsage { .. } => Vec::new(),
        }
    }

    fn max_turns(&mut self) -> Vec<Value> {
        self.max_turns_hit = true;
        Vec::new()
    }

    fn finish(&mut self, end: &TurnEnd<'_>) -> Vec<Value> {
        let mut out = Vec::new();
        if let Some(line) = self.flush_assistant(None) {
            out.push(line);
        }
        let (subtype, is_error) = self.terminal_kind(end.stop_reason);
        let mut line = self.result_line(
            subtype,
            is_error,
            end.duration_ms,
            end.usage,
            end.request_id,
            None,
        );
        if !is_error {
            super::attach_structured_output(&mut line, end.structured_output.clone());
        }
        out.push(line);
        out
    }

    fn error(
        &mut self,
        message: &str,
        usage: Option<&Value>,
        duration_ms: u64,
        _stop_reason: Option<&str>,
    ) -> Vec<Value> {
        // A failure before the session opens is stderr only. Official `stream-json`
        // writes no stdout line for "not signed in" or a missing resume target.
        if !self.begun {
            return Vec::new();
        }
        let mut out = Vec::new();
        if let Some(line) = self.flush_assistant(None) {
            out.push(line);
        }
        out.push(self.result_line(
            "error_during_execution",
            true,
            duration_ms,
            usage,
            "",
            Some(message),
        ));
        out
    }
}

fn stream_permission_mode(mode: Option<&str>) -> &'static str {
    match mode {
        Some("default") => "default",
        Some("acceptEdits") => "acceptEdits",
        Some("auto") => "auto",
        Some("dontAsk") => "dontAsk",
        Some("bypassPermissions") => "bypassPermissions",
        Some("plan") => "plan",
        _ => "default",
    }
}

fn arguments_json(raw_input: &Value) -> String {
    match raw_input {
        Value::Null => "{}".to_string(),
        Value::String(text) => text.clone(),
        other => serde_json::to_string(other).unwrap_or_else(|_| "{}".to_string()),
    }
}

fn tool_result(raw_output: &Value, content: &Value) -> Value {
    if raw_output.is_null() { content.clone() } else { raw_output.clone() }
}

/// Which `tool_call` key a headless line uses.
///
/// File reads and shell commands take the names from 1.0.100. Every other tool
/// stays `function`. A renamed first-party tool is recognized by `x.ai/tool` kind.
#[derive(Clone, Copy)]
enum ToolBody {
    Read,
    Shell,
    Function,
}

fn classify_tool(name: &str, kind: Option<&str>) -> ToolBody {
    match name {
        "read_file" | "read" | "hashline_read" => ToolBody::Read,
        "bash" | "run_terminal_cmd" | "run_terminal_command" | "shell" => ToolBody::Shell,
        _ => match kind {
            Some("read") => ToolBody::Read,
            Some("execute") => ToolBody::Shell,
            _ => ToolBody::Function,
        },
    }
}

fn parsed_arguments(arguments: &str) -> Value {
    serde_json::from_str(arguments).unwrap_or(Value::Null)
}

fn first_str<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| {
        value
            .get(*key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    })
}

/// Model-sent `offset` / `limit`, including `0`. Absent when the model did not send the key.
fn arg_number(value: &Value, key: &str) -> Option<Value> {
    match value.get(key)? {
        Value::Number(number) => Some(Value::Number(number.clone())),
        Value::String(text) => text.parse::<i64>().ok().map(|number| json!(number)),
        _ => None,
    }
}

fn read_args(raw: &Value) -> Value {
    let mut args = Map::new();
    if let Some(path) = first_str(raw, &["path", "target_file", "file_path"]) {
        args.insert("path".into(), json!(path));
    }
    if let Some(offset) = arg_number(raw, "offset") {
        args.insert("offset".into(), offset);
    }
    if let Some(limit) = arg_number(raw, "limit") {
        args.insert("limit".into(), limit);
    }
    Value::Object(args)
}

fn shell_args(raw: &Value) -> Value {
    let mut args = Map::new();
    if let Some(command) = first_str(raw, &["command"]) {
        args.insert("command".into(), json!(command));
    }
    if let Some(description) = first_str(raw, &["description"]) {
        args.insert("description".into(), json!(description));
    }
    Value::Object(args)
}

fn typed_output(raw: &Value) -> Option<ToolOutput> {
    serde_json::from_value(raw.clone()).ok()
}

fn function_tool_call(
    name: &str,
    arguments: &str,
    raw_output: Option<&Value>,
    content: &Value,
) -> (&'static str, Value) {
    let mut function = Map::new();
    function.insert("name".into(), json!(name));
    function.insert("arguments".into(), json!(arguments));
    if let Some(raw_output) = raw_output {
        function.insert("result".into(), tool_result(raw_output, content));
    }
    ("function", Value::Object(function))
}

fn read_tool_call(
    arguments: &str,
    raw_output: Option<&Value>,
    content: &Value,
    failed: bool,
) -> (&'static str, Value) {
    let mut call = Map::new();
    call.insert("args".into(), read_args(&parsed_arguments(arguments)));
    if let Some(raw_output) = raw_output {
        call.insert("result".into(), read_result(raw_output, content, failed));
    }
    ("readToolCall", Value::Object(call))
}

fn shell_tool_call(
    arguments: &str,
    raw_output: Option<&Value>,
    content: &Value,
    failed: bool,
) -> (&'static str, Value) {
    let args = shell_args(&parsed_arguments(arguments));
    let mut call = Map::new();
    call.insert("args".into(), args.clone());
    if let Some(raw_output) = raw_output {
        call.insert(
            "result".into(),
            shell_result(raw_output, content, &args, failed),
        );
    }
    ("shellToolCall", Value::Object(call))
}

/// `content` is the file text (`raw_output`), not the line-numbered model view.
/// `totalLines` of 0 and `isEmpty: false` are omitted. An image or PDF-as-images
/// read has neither `content` nor `path`.
fn read_result(raw: &Value, content: &Value, failed: bool) -> Value {
    if let Some(ToolOutput::ReadFile(read)) = typed_output(raw) {
        return match read {
            ReadFileOutput::FileContent(file) => read_file_success(&file),
            ReadFileOutput::ImageContent(_) | ReadFileOutput::PdfPageImages(_) => {
                json!({"success": {}})
            }
            ReadFileOutput::FileNotFound(message)
            | ReadFileOutput::IsADirectory(message)
            | ReadFileOutput::PermissionDenied(message)
            | ReadFileOutput::FileTooLarge(message)
            | ReadFileOutput::FileReadError(message)
            | ReadFileOutput::ImageSizeError(message) => read_error(&message),
        };
    }
    if failed {
        return read_error(&fallback_text(raw, content));
    }
    let text = fallback_text(raw, content);
    if raw.is_string() || !text.is_empty() {
        return read_text_success(&text);
    }
    json!({"success": {}})
}

fn read_file_success(file: &FileContent) -> Value {
    let text = if file.raw_output.is_empty() {
        file.content.clone()
    } else {
        file.raw_output.clone()
    };
    read_text_success_with_path(
        &text,
        file.total_lines,
        &file.absolute_path.to_string_lossy(),
    )
}

fn read_text_success(text: &str) -> Value {
    read_text_success_with_path(text, 0, "")
}

fn read_text_success_with_path(text: &str, total_lines: usize, path: &str) -> Value {
    let mut success = Map::new();
    success.insert("content".into(), json!(text));
    if total_lines != 0 {
        success.insert("totalLines".into(), json!(total_lines));
    }
    if text.is_empty() {
        success.insert("isEmpty".into(), json!(true));
    }
    if !path.is_empty() {
        success.insert("path".into(), json!(path));
    }
    json!({"success": Value::Object(success)})
}

fn read_error(message: &str) -> Value {
    let mut error = Map::new();
    if !message.is_empty() {
        error.insert("errorMessage".into(), json!(message));
    }
    json!({"error": Value::Object(error)})
}

/// Shell `stdout` is the combined output bytes as text. `output_for_prompt`
/// is the model header (`exit: N`) and is not the stream. Exit `0` and the
/// `-1` placeholder omit `exitCode`. `isBackground` sits beside success or failure.
fn shell_result(raw: &Value, content: &Value, args: &Value, failed: bool) -> Value {
    if let Some(output) = typed_output(raw) {
        match output {
            ToolOutput::Bash(bash) => return shell_from_bash(&bash, args),
            ToolOutput::BackgroundTaskStarted(started) => {
                return shell_from_background(&started, args);
            }
            _ => {}
        }
    }
    let command = first_str(args, &["command"]).unwrap_or("");
    if failed || is_error_object(raw) {
        return json!({"spawnError": spawn_error(command, &fallback_text(raw, content))});
    }
    text_only_shell(
        command,
        &fallback_text(raw, content),
        raw.is_string() || content_has_text(content),
    )
}

fn shell_from_bash(bash: &BashOutput, args: &Value) -> Value {
    let background = matches!(
        bash.signal.as_deref(),
        Some("backgrounded" | "auto_backgrounded")
    );
    let abort = shell_abort(bash);
    let signal = bash
        .signal
        .as_deref()
        .filter(|_| !background)
        .and_then(posix_signal_label);
    let success = background || (abort.is_none() && signal.is_none() && bash.exit_code == 0);
    let mut body = Map::new();
    let command = if bash.command.is_empty() {
        first_str(args, &["command"]).unwrap_or("").to_string()
    } else {
        bash.command.clone()
    };
    insert_nonempty(&mut body, "command", &command);
    if !background && bash.exit_code != 0 && bash.exit_code != -1 {
        body.insert("exitCode".into(), json!(bash.exit_code));
    }
    if let Some(signal) = signal {
        body.insert("signal".into(), json!(signal));
    }
    let stdout = String::from_utf8_lossy(&bash.output);
    insert_nonempty(&mut body, "stdout", stdout.as_ref());
    body.insert("outputTruncated".into(), json!(bash.truncated));
    body.insert(
        "outputTotalBytes".into(),
        json!(bash.total_bytes.to_string()),
    );
    if !bash.output_file.is_empty() && (bash.truncated || background) {
        body.insert(
            "outputLocation".into(),
            json!({"filePath": bash.output_file}),
        );
    }
    if let Some(reason) = abort {
        body.insert("aborted".into(), json!(true));
        body.insert("abortReason".into(), json!(reason));
    }
    let mut result = Map::new();
    result.insert(
        if success { "success" } else { "failure" }.into(),
        Value::Object(body),
    );
    result.insert("isBackground".into(), json!(background));
    Value::Object(result)
}

fn shell_from_background(started: &BackgroundTaskStarted, args: &Value) -> Value {
    let mut body = Map::new();
    let command = if started.command.is_empty() {
        first_str(args, &["command"]).unwrap_or("").to_string()
    } else {
        started.command.clone()
    };
    insert_nonempty(&mut body, "command", &command);
    if !started.output_file.is_empty() {
        body.insert(
            "outputLocation".into(),
            json!({"filePath": started.output_file}),
        );
    }
    if let Some(pid) = started.pid.filter(|pid| *pid != 0) {
        body.insert("pid".into(), json!(pid));
    }
    json!({
        "success": Value::Object(body),
        "isBackground": true,
    })
}

fn text_only_shell(command: &str, text: &str, known_text: bool) -> Value {
    let mut body = Map::new();
    insert_nonempty(&mut body, "command", command);
    insert_nonempty(&mut body, "stdout", text);
    if known_text {
        body.insert("outputTotalBytes".into(), json!(text.len().to_string()));
    }
    json!({"success": Value::Object(body)})
}

fn spawn_error(command: &str, error: &str) -> Value {
    let mut body = Map::new();
    insert_nonempty(&mut body, "command", command);
    insert_nonempty(&mut body, "error", error);
    Value::Object(body)
}

fn shell_abort(bash: &BashOutput) -> Option<&'static str> {
    if matches!(
        bash.signal.as_deref(),
        Some("backgrounded" | "auto_backgrounded")
    ) {
        return None;
    }
    if bash.timed_out || matches!(bash.signal.as_deref(), Some("timeout" | "max_runtime")) {
        return Some("SHELL_ABORT_REASON_TIMEOUT");
    }
    if matches!(bash.signal.as_deref(), Some("cancelled" | "killed")) {
        return Some("SHELL_ABORT_REASON_USER_ABORT");
    }
    None
}

fn posix_signal_label(raw: &str) -> Option<String> {
    if let Some(name) = raw
        .strip_prefix("signal ")
        .and_then(|rest| rest.trim().parse::<i32>().ok())
        .and_then(signal_name)
    {
        return Some(name.to_string());
    }
    signal_name_from_label(raw).map(str::to_string)
}

fn signal_name(number: i32) -> Option<&'static str> {
    Some(match number {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        7 => "SIGBUS",
        8 => "SIGFPE",
        9 => "SIGKILL",
        10 => "SIGUSR1",
        11 => "SIGSEGV",
        12 => "SIGUSR2",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        16 => "SIGSTKFLT",
        17 => "SIGCHLD",
        18 => "SIGCONT",
        19 => "SIGSTOP",
        20 => "SIGTSTP",
        21 => "SIGTTIN",
        22 => "SIGTTOU",
        23 => "SIGURG",
        24 => "SIGXCPU",
        25 => "SIGXFSZ",
        26 => "SIGVTALRM",
        27 => "SIGPROF",
        28 => "SIGWINCH",
        29 => "SIGIO",
        30 => "SIGPWR",
        31 => "SIGSYS",
        _ => return None,
    })
}

fn signal_name_from_label(raw: &str) -> Option<&'static str> {
    Some(match raw {
        "SIGHUP" => "SIGHUP",
        "SIGINT" => "SIGINT",
        "SIGQUIT" => "SIGQUIT",
        "SIGILL" => "SIGILL",
        "SIGTRAP" => "SIGTRAP",
        "SIGABRT" => "SIGABRT",
        "SIGBUS" => "SIGBUS",
        "SIGFPE" => "SIGFPE",
        "SIGKILL" => "SIGKILL",
        "SIGUSR1" => "SIGUSR1",
        "SIGSEGV" => "SIGSEGV",
        "SIGUSR2" => "SIGUSR2",
        "SIGPIPE" => "SIGPIPE",
        "SIGALRM" => "SIGALRM",
        "SIGTERM" => "SIGTERM",
        "SIGSTKFLT" => "SIGSTKFLT",
        "SIGCHLD" => "SIGCHLD",
        "SIGCONT" => "SIGCONT",
        "SIGSTOP" => "SIGSTOP",
        "SIGTSTP" => "SIGTSTP",
        "SIGTTIN" => "SIGTTIN",
        "SIGTTOU" => "SIGTTOU",
        "SIGURG" => "SIGURG",
        "SIGXCPU" => "SIGXCPU",
        "SIGXFSZ" => "SIGXFSZ",
        "SIGVTALRM" => "SIGVTALRM",
        "SIGPROF" => "SIGPROF",
        "SIGWINCH" => "SIGWINCH",
        "SIGIO" => "SIGIO",
        "SIGPWR" => "SIGPWR",
        "SIGSYS" => "SIGSYS",
        _ => return None,
    })
}

fn insert_nonempty(map: &mut Map<String, Value>, key: &str, text: &str) {
    if !text.is_empty() {
        map.insert(key.to_string(), json!(text));
    }
}

fn is_error_object(raw: &Value) -> bool {
    let Some(object) = raw.as_object() else {
        return false;
    };
    object.contains_key("error") || object.contains_key("message")
}

fn fallback_text(raw: &Value, content: &Value) -> String {
    if let Some(text) = raw.as_str() {
        return text.to_string();
    }
    if let Some(text) = raw
        .get("message")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
    {
        return text.to_string();
    }
    if let Some(text) = raw
        .get("error")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
    {
        return text.to_string();
    }
    content_text(content)
}

fn content_has_text(value: &Value) -> bool {
    !content_text(value).is_empty()
}

fn content_text(value: &Value) -> String {
    let mut out = String::new();
    collect_text(value, &mut out);
    out
}

fn collect_text(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("text")
                && let Some(text) = map.get("text").and_then(Value::as_str)
            {
                out.push_str(text);
                return;
            }
            if let Some(inner) = map.get("content") {
                collect_text(inner, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_text(item, out);
            }
        }
        _ => {}
    }
}

fn terminal_subtype(status: Option<proto::ToolCallStatus>) -> Option<&'static str> {
    match status {
        Some(proto::ToolCallStatus::Completed) => Some("completed"),
        Some(proto::ToolCallStatus::Failed) => Some("failed"),
        _ => None,
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn duration_api_ms(usage: Option<&Value>, duration_ms: u64) -> u64 {
    let api = usage
        .and_then(|value| serde_json::from_value::<PromptUsage>(value.clone()).ok())
        .map(|parsed| parsed.totals.api_duration_ms)
        .unwrap_or(0);
    if api > 0 { api } else { duration_ms }
}

/// CamelCase `result.usage`. `inputTokens` is the uncached prompt portion.
/// `cacheWriteTokens` is cache creation. Absent usage is omitted, not zero-filled.
fn stream_usage(usage: Option<&Value>) -> Option<Value> {
    let parsed = serde_json::from_value::<PromptUsage>(usage?.clone()).ok()?;
    let totals = &parsed.totals;
    let no_tokens = totals.model_calls == 0
        && totals.input_tokens == 0
        && totals.output_tokens == 0
        && totals.cached_read_tokens == 0
        && totals.cache_creation_tokens == 0
        && parsed.model_usage.is_empty();
    if parsed.usage_is_incomplete && no_tokens {
        return None;
    }
    let input = totals
        .input_tokens
        .saturating_sub(totals.cached_read_tokens)
        .saturating_sub(totals.cache_creation_tokens);
    Some(json!({
        "inputTokens": input,
        "outputTokens": totals.output_tokens,
        "cacheReadTokens": totals.cached_read_tokens,
        "cacheWriteTokens": totals.cache_creation_tokens,
        "reasoningTokens": totals.reasoning_tokens,
    }))
}

#[cfg(test)]
mod tests {
    use super::super::{Reducer, SessionContext, StreamEvent, TurnEnd, reducer_for};
    use super::*;
    use crate::headless::OutputFormat;
    use agent_client_protocol as proto;
    use xai_grok_tools::types::output::{
        BackgroundTaskStarted, BashOutput, FileContent, ImageContent, ReadFileOutput, ToolOutput,
    };

    fn context(user_texts: Vec<String>, cli_permission_mode: Option<String>, api_key: bool) -> SessionContext {
        SessionContext {
            session_id: "sess-1".into(),
            model: Some("grok-4.7".into()),
            cwd: "/repo".into(),
            permission_mode: Some("bypassPermissions".into()),
            mcp_servers: Vec::new(),
            include_partial_messages: false,
            api_key_auth: api_key,
            context_window: None,
            user_texts,
            cli_permission_mode,
        }
    }

    fn opened() -> Box<dyn Reducer> {
        let mut reducer = reducer_for(OutputFormat::StreamJson).expect("stream-json reducer");
        let _ = reducer.begin(context(vec!["Reply with the single word pong.".into()], None, false));
        reducer
    }

    fn tool_kind_for(name: &str) -> &'static str {
        match name {
            "bash" | "run_terminal_cmd" | "run_terminal_command" | "shell" => "execute",
            "read_file" | "read" | "hashline_read" => "read",
            _ => "other",
        }
    }

    fn tool_call(name: &str, raw_input: Value) -> StreamEvent {
        tool_call_with_kind(name, tool_kind_for(name), raw_input)
    }

    fn tool_call_with_kind(name: &str, kind: &str, raw_input: Value) -> StreamEvent {
        StreamEvent::ToolCall(super::super::ToolCallEvent {
            tool_call_id: "call-1".into(),
            title: name.into(),
            tool_kind: Some(kind.into()),
            status: Some(proto::ToolCallStatus::InProgress),
            tool_name: name.into(),
            raw_input,
            content: json!([]),
            locations: json!([]),
            backend_web_search: false,
        })
    }

    fn tool_update(status: proto::ToolCallStatus, raw_output: Value) -> StreamEvent {
        StreamEvent::ToolCallUpdate(super::super::ToolCallUpdateEvent {
            tool_call_id: "call-1".into(),
            status: Some(status),
            content: json!([]),
            raw_output,
            locations: json!([]),
        })
    }

    fn usage() -> Value {
        json!({
            "inputTokens": 100,
            "outputTokens": 10,
            "cachedReadTokens": 40,
            "cacheCreationTokens": 5,
            "reasoningTokens": 3,
            "apiDurationMs": 80,
            "totalTokens": 155,
        })
    }

    #[test]
    fn stream_json_writes_init_user_assistant_tool_and_result() {
        use clap::ValueEnum;
        let parsed = OutputFormat::from_str("stream-json", true).expect("clap name");
        assert_eq!(parsed, OutputFormat::StreamJson);
        assert!(reducer_for(OutputFormat::Plain).is_none());

        let mut reducer = reducer_for(OutputFormat::StreamJson).expect("reducer");
        let opened = reducer.begin(context(
            vec!["Read note.txt".into()],
            None,
            false,
        ));
        let init = opened.first().expect("init");
        assert_eq!(init["type"], "system");
        assert_eq!(init["subtype"], "init");
        assert_eq!(init["apiKeySource"], "login");
        assert_eq!(init["cwd"], "/repo");
        assert_eq!(init["session_id"], "sess-1");
        assert_eq!(init["model"], "grok-4.7");
        assert_eq!(
            init["permissionMode"], "default",
            "yolo's effective mode is not the stream-json permissionMode: {init}"
        );
        assert!(init.get("uuid").is_none(), "init has no uuid: {init}");
        assert!(init.get("tools").is_none(), "init has no tools: {init}");
        assert!(init.get("mcp_servers").is_none(), "{init}");
        assert!(init.get("skills").is_none(), "{init}");
        assert!(init.get("slash_commands").is_none(), "{init}");

        let user = opened.get(1).expect("user echo");
        assert_eq!(user["type"], "user");
        assert_eq!(user["session_id"], "sess-1");
        assert_eq!(user["message"]["role"], "user");
        assert_eq!(user["message"]["content"][0]["type"], "text");
        assert_eq!(user["message"]["content"][0]["text"], "Read note.txt");

        assert!(
            reducer
                .reduce(StreamEvent::AgentMessage("I'll read `note.txt`.".into()))
                .is_empty()
        );
        assert!(
            reducer
                .reduce(StreamEvent::AgentThought("hidden".into()))
                .is_empty(),
            "thoughts are not stream-json lines"
        );
        let started = reducer.reduce(tool_call(
            "read_file",
            json!({"target_file": "note.txt"}),
        ));
        assert_eq!(started.len(), 2, "assistant text flushes before the tool: {started:?}");
        let assistant = &started[0];
        assert_eq!(assistant["type"], "assistant");
        assert_eq!(assistant["message"]["content"][0]["text"], "I'll read `note.txt`.");
        assert!(assistant.get("uuid").is_none(), "{assistant}");
        assert!(assistant["message"].get("id").is_none(), "{assistant}");
        assert!(assistant["message"].get("model").is_none(), "{assistant}");
        let stamp = assistant["timestamp_ms"].as_u64().expect("tool-boundary stamp");
        let call = &started[1];
        assert_eq!(call["type"], "tool_call");
        assert_eq!(call["subtype"], "started");
        assert_eq!(call["call_id"], "call-1");
        assert!(call["tool_call"].get("function").is_none(), "{call}");
        assert_eq!(call["tool_call"]["readToolCall"]["args"]["path"], "note.txt");
        assert!(
            call["tool_call"]["readToolCall"].get("result").is_none(),
            "{call}"
        );
        assert_eq!(call["tool_call"]["startedAtMs"], stamp.to_string());
        assert_eq!(call["timestamp_ms"], stamp);

        let payload = file_read_output("1|hello\n", "hello\n", "/repo/note.txt", 1);
        let completed = reducer.reduce(tool_update(proto::ToolCallStatus::Completed, payload));
        let done = completed.first().expect("completed tool");
        assert_eq!(done["subtype"], "completed");
        assert_eq!(done["call_id"], "call-1");
        assert_eq!(done["tool_call"]["readToolCall"]["args"]["path"], "note.txt");
        let success = &done["tool_call"]["readToolCall"]["result"]["success"];
        assert_eq!(success["content"], "hello\n");
        assert_eq!(success["totalLines"], 1);
        assert_eq!(success["path"], "/repo/note.txt");
        assert!(success.get("isEmpty").is_none(), "{success}");
        let completed_at = done["tool_call"]["completedAtMs"]
            .as_str()
            .expect("completedAtMs string");
        assert_eq!(done["timestamp_ms"], completed_at.parse::<u64>().unwrap());
        assert!(
            reducer
                .reduce(tool_update(proto::ToolCallStatus::Completed, json!("again")))
                .is_empty(),
            "a second completion does not repeat the line"
        );

        assert!(
            reducer
                .reduce(StreamEvent::AgentMessage("```\nhello\n```".into()))
                .is_empty()
        );
        let usage = usage();
        let finished = reducer.finish(&TurnEnd {
            stop_reason: "end_turn",
            session_id: "sess-1",
            request_id: "req-1",
            usage: Some(&usage),
            structured_output: Some(Ok(json!({"ok": true}))),
            result_text: "ignored",
            duration_ms: 90,
        });
        let final_text = finished.first().expect("final assistant");
        assert_eq!(final_text["type"], "assistant");
        assert_eq!(final_text["message"]["content"][0]["text"], "```\nhello\n```");
        assert!(
            final_text.get("timestamp_ms").is_none(),
            "the closing assistant line has no timestamp: {final_text}"
        );
        let result = finished.get(1).expect("result");
        assert_eq!(result["type"], "result");
        assert_eq!(result["subtype"], "success");
        assert_eq!(result["is_error"], false);
        assert_eq!(result["duration_ms"], 90);
        assert_eq!(result["duration_api_ms"], 80);
        assert_eq!(
            result["result"], "I'll read `note.txt`.```\nhello\n```",
            "assistant texts join with no separator, and thoughts stay out"
        );
        assert_eq!(result["session_id"], "sess-1");
        assert_eq!(result["request_id"], "req-1");
        assert_eq!(result["usage"]["inputTokens"], 55);
        assert_eq!(result["usage"]["outputTokens"], 10);
        assert_eq!(result["usage"]["cacheReadTokens"], 40);
        assert_eq!(result["usage"]["cacheWriteTokens"], 5);
        assert_eq!(result["usage"]["reasoningTokens"], 3);
        assert!(result["usage"].get("input_tokens").is_none());
        assert!(result.get("uuid").is_none(), "{result}");
        assert!(result.get("num_turns").is_none(), "{result}");
        assert!(result.get("stop_reason").is_none(), "{result}");
        assert!(result.get("modelUsage").is_none(), "{result}");
        assert!(result.get("errors").is_none(), "{result}");
        assert_eq!(result["structuredOutput"], json!({"ok": true}));
    }

    #[test]
    fn stream_json_permission_and_api_key_follow_the_flag() {
        let mut reducer = reducer_for(OutputFormat::StreamJson).expect("reducer");
        let lines = reducer.begin(context(
            vec!["one".into(), "two".into()],
            Some("auto".into()),
            true,
        ));
        let init = lines.first().expect("init");
        assert_eq!(init["permissionMode"], "auto");
        assert_eq!(init["apiKeySource"], "user");
        let user = lines.get(1).expect("user");
        assert_eq!(user["message"]["content"][0]["text"], "one");
        assert_eq!(user["message"]["content"][1]["text"], "two");

        let mut unknown = reducer_for(OutputFormat::StreamJson).expect("reducer");
        let lines = unknown.begin(context(Vec::new(), Some("nope".into()), false));
        assert_eq!(lines.len(), 1, "no prompt means no user line");
        assert_eq!(lines[0]["permissionMode"], "default");
    }

    #[test]
    fn stream_json_error_before_open_writes_nothing_and_max_turns_is_a_result() {
        let mut reducer = reducer_for(OutputFormat::StreamJson).expect("reducer");
        assert!(
            reducer.error("Not signed in", None, 0, None).is_empty(),
            "pre-session failures stay off stdout"
        );

        let mut reducer = opened();
        reducer.reduce(StreamEvent::AgentMessage("partial".into()));
        let lines = reducer.error("Couldn't set model", None, 12, None);
        let assistant = lines.first().expect("flushed text");
        assert_eq!(assistant["message"]["content"][0]["text"], "partial");
        let result = lines.get(1).expect("error result");
        assert_eq!(result["subtype"], "error_during_execution");
        assert_eq!(result["is_error"], true);
        assert_eq!(result["result"], "partial");
        assert_eq!(result["errors"][0], "Couldn't set model");
        assert_eq!(result["duration_ms"], 12);
        assert_eq!(result["duration_api_ms"], 12);
        assert!(result.get("request_id").is_none(), "{result}");
        assert!(result.get("uuid").is_none(), "{result}");

        let mut reducer = opened();
        assert!(reducer.max_turns().is_empty());
        reducer.reduce(StreamEvent::AgentMessage("stopped".into()));
        let lines = reducer.finish(&TurnEnd {
            stop_reason: "max_turn_requests",
            session_id: "sess-1",
            request_id: "req-9",
            usage: None,
            structured_output: None,
            result_text: "",
            duration_ms: 4,
        });
        let result = lines.last().expect("max-turns result");
        assert_eq!(result["subtype"], "error_max_turns");
        assert_eq!(result["is_error"], true);
        assert_eq!(result["result"], "stopped");
        assert!(result.get("usage").is_none(), "{result}");
        assert!(result.get("structuredOutput").is_none(), "{result}");
    }

    #[test]
    fn stream_json_failed_tool_is_not_completed() {
        let mut reducer = opened();
        let _ = reducer.reduce(tool_call("grep", json!({"pattern": "x"})));
        let lines = reducer.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            json!({"error": "exit 1"}),
        ));
        let failed = lines.first().expect("failed tool");
        assert_eq!(failed["subtype"], "failed");
        assert_eq!(failed["tool_call"]["function"]["name"], "grep");
        assert_eq!(
            failed["tool_call"]["function"]["arguments"],
            "{\"pattern\":\"x\"}"
        );
        assert_eq!(failed["tool_call"]["function"]["result"]["error"], "exit 1");
        assert!(failed["tool_call"].get("shellToolCall").is_none(), "{failed}");
    }

    #[test]
    fn stream_json_shell_stdout_is_text() {
        let mut reducer = opened();
        let started = reducer.reduce(tool_call(
            "run_terminal_cmd",
            json!({"command": "ls", "description": "list files", "extra": ""}),
        ));
        let call = started.first().expect("started shell");
        assert_eq!(call["subtype"], "started");
        assert!(call["tool_call"].get("function").is_none(), "{call}");
        assert_eq!(
            call["tool_call"]["shellToolCall"]["args"]["command"], "ls"
        );
        assert_eq!(
            call["tool_call"]["shellToolCall"]["args"]["description"],
            "list files"
        );
        assert!(
            call["tool_call"]["shellToolCall"]["args"].get("extra").is_none(),
            "{call}"
        );

        let completed = reducer.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            bash_output("ls", "a.rs\n", 0, false, None, false, "", 5),
        ));
        let done = completed.first().expect("completed shell");
        assert_eq!(done["subtype"], "completed");
        let result = &done["tool_call"]["shellToolCall"]["result"];
        let success = &result["success"];
        assert_eq!(success["command"], "ls");
        assert_eq!(success["stdout"], "a.rs\n");
        assert_eq!(success["outputTruncated"], false);
        assert_eq!(success["outputTotalBytes"], "5");
        assert!(success.get("exitCode").is_none(), "{success}");
        assert!(success.get("stderr").is_none(), "{success}");
        assert!(success.get("signal").is_none(), "{success}");
        assert_eq!(result["isBackground"], false);
        assert!(done.get("model_call_id").is_none(), "{done}");

        let mut truncated = opened();
        let _ = truncated.reduce(tool_call("bash", json!({"command": "yes"})));
        let lines = truncated.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            bash_output("yes", "hi", 0, true, None, false, "/tmp/yes.log", 100),
        ));
        let success = &lines.first().expect("truncated")["tool_call"]["shellToolCall"]["result"]["success"];
        assert_eq!(success["stdout"], "hi");
        assert_eq!(success["outputTruncated"], true);
        assert_eq!(success["outputTotalBytes"], "100");
        assert_eq!(success["outputLocation"]["filePath"], "/tmp/yes.log");
        assert!(success.get("exitCode").is_none(), "{success}");
    }

    #[test]
    fn stream_json_shell_failure_timeout_signal_and_background() {
        let mut failed = opened();
        let _ = failed.reduce(tool_call("bash", json!({"command": "false"})));
        let lines = failed.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            bash_output("false", "nope\n", 1, false, None, false, "", 5),
        ));
        let done = lines.first().expect("failed shell");
        assert_eq!(done["subtype"], "completed");
        let failure = &done["tool_call"]["shellToolCall"]["result"]["failure"];
        assert_eq!(failure["stdout"], "nope\n");
        assert_eq!(failure["exitCode"], 1);
        assert_eq!(
            done["tool_call"]["shellToolCall"]["result"]["isBackground"],
            false
        );

        let mut timed_out = opened();
        let _ = timed_out.reduce(tool_call("bash", json!({"command": "sleep 9"})));
        let lines = timed_out.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            bash_output("sleep 9", "partial", -1, false, Some("timeout"), true, "", 7),
        ));
        let failure = &lines.first().expect("timeout")["tool_call"]["shellToolCall"]["result"]["failure"];
        assert_eq!(failure["aborted"], true);
        assert_eq!(failure["abortReason"], "SHELL_ABORT_REASON_TIMEOUT");
        assert_eq!(failure["stdout"], "partial");
        assert!(failure.get("exitCode").is_none(), "{failure}");
        assert!(failure.get("signal").is_none(), "{failure}");

        let mut signalled = opened();
        let _ = signalled.reduce(tool_call("bash", json!({"command": "sleep 9"})));
        let lines = signalled.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            bash_output("sleep 9", "", -1, false, Some("signal 9"), false, "", 0),
        ));
        let failure = &lines.first().expect("signal")["tool_call"]["shellToolCall"]["result"]["failure"];
        assert_eq!(failure["signal"], "SIGKILL");
        assert!(failure.get("exitCode").is_none(), "{failure}");
        assert!(failure.get("stdout").is_none(), "{failure}");
        assert!(failure.get("aborted").is_none(), "{failure}");
        assert_eq!(failure["outputTotalBytes"], "0");
        assert_eq!(failure["outputTruncated"], false);

        let mut oom = opened();
        let _ = oom.reduce(tool_call("bash", json!({"command": "mem"})));
        let lines = oom.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            bash_output("mem", "", 137, false, Some("oom"), false, "", 0),
        ));
        let failure = &lines.first().expect("oom")["tool_call"]["shellToolCall"]["result"]["failure"];
        assert_eq!(failure["exitCode"], 137);
        assert!(failure.get("signal").is_none(), "{failure}");
        assert!(failure.get("oomKill").is_none(), "{failure}");

        let mut cancelled = opened();
        let _ = cancelled.reduce(tool_call("bash", json!({"command": "sleep 9"})));
        let lines = cancelled.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            bash_output("sleep 9", "", -1, false, Some("cancelled"), false, "", 0),
        ));
        let failure = &lines.first().expect("cancel")["tool_call"]["shellToolCall"]["result"]["failure"];
        assert_eq!(failure["aborted"], true);
        assert_eq!(failure["abortReason"], "SHELL_ABORT_REASON_USER_ABORT");
        assert!(failure.get("exitCode").is_none(), "{failure}");
        assert!(failure.get("signal").is_none(), "{failure}");

        let mut background = opened();
        let _ = background.reduce(tool_call("bash", json!({"command": "make"})));
        let lines = background.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            background_output("make", "/tmp/make.log", Some(4242)),
        ));
        let result = &lines.first().expect("background")["tool_call"]["shellToolCall"]["result"];
        assert_eq!(result["isBackground"], true);
        assert_eq!(result["success"]["command"], "make");
        assert_eq!(result["success"]["outputLocation"]["filePath"], "/tmp/make.log");
        assert_eq!(result["success"]["pid"], 4242);
        assert!(result["success"].get("exitCode").is_none(), "{result}");
        assert!(result.get("spawnError").is_none(), "{result}");

        let mut refused = opened();
        let _ = refused.reduce(tool_call("bash", json!({"command": "rm -rf /"})));
        let lines = refused.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            json!({"error": "rejected", "message": "command refused"}),
        ));
        let spawn = &lines.first().expect("refused")["tool_call"]["shellToolCall"]["result"]["spawnError"];
        assert_eq!(spawn["command"], "rm -rf /");
        assert_eq!(spawn["error"], "command refused");
        assert!(
            lines.first().expect("refused")["tool_call"]["shellToolCall"]["result"]
                .get("isBackground")
                .is_none()
        );

        let mut renamed = opened();
        let started = renamed.reduce(tool_call_with_kind(
            "custom_shell",
            "execute",
            json!({"command": "pwd"}),
        ));
        assert!(
            started
                .first()
                .expect("renamed")["tool_call"]
                .get("shellToolCall")
                .is_some()
        );
    }

    #[test]
    fn stream_json_read_error_image_and_zero_window() {
        let mut reducer = opened();
        let started = reducer.reduce(tool_call(
            "read_file",
            json!({"target_file": "note.txt", "offset": 0, "limit": 0}),
        ));
        let args = &started.first().expect("start")["tool_call"]["readToolCall"]["args"];
        assert_eq!(args["path"], "note.txt");
        assert_eq!(args["offset"], 0);
        assert_eq!(args["limit"], 0);

        let missing = reducer.reduce(tool_update(
            proto::ToolCallStatus::Failed,
            serde_json::to_value(ToolOutput::ReadFile(ReadFileOutput::FileNotFound(
                "Error: note.txt does not exist.".into(),
            )))
            .expect("read error json"),
        ));
        let done = missing.first().expect("missing file");
        assert_eq!(done["subtype"], "completed");
        assert_eq!(
            done["tool_call"]["readToolCall"]["result"]["error"]["errorMessage"],
            "Error: note.txt does not exist."
        );
        assert!(
            done["tool_call"]["readToolCall"]["result"].get("success").is_none(),
            "{done}"
        );

        let mut image = opened();
        let _ = image.reduce(tool_call("read", json!({"path": "pic.png"})));
        let lines = image.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            serde_json::to_value(ToolOutput::ReadFile(ReadFileOutput::ImageContent(
                ImageContent {
                    data: "aaaa".into(),
                    mime_type: "image/png".into(),
                    annotations: None,
                    uri: Some("file:///tmp/pic.png".into()),
                    meta: None,
                },
            )))
            .expect("image json"),
        ));
        let success = &lines.first().expect("image")["tool_call"]["readToolCall"]["result"]["success"];
        assert!(success.get("content").is_none(), "{success}");
        assert!(success.get("path").is_none(), "{success}");
        assert!(success.get("isEmpty").is_none(), "{success}");

        let mut empty = opened();
        let _ = empty.reduce(tool_call("hashline_read", json!({"file_path": "empty.txt"})));
        let lines = empty.reduce(tool_update(
            proto::ToolCallStatus::Completed,
            file_read_output("", "", "/repo/empty.txt", 0),
        ));
        let success = &lines.first().expect("empty")["tool_call"]["readToolCall"]["result"]["success"];
        assert_eq!(
            lines.first().expect("empty")["tool_call"]["readToolCall"]["args"]["path"],
            "empty.txt"
        );
        assert_eq!(success["content"], "");
        assert_eq!(success["isEmpty"], true);
        assert_eq!(success["path"], "/repo/empty.txt");
        assert!(success.get("totalLines").is_none(), "{success}");
    }

    fn file_read_output(content: &str, raw_output: &str, path: &str, total_lines: usize) -> Value {
        serde_json::to_value(ToolOutput::ReadFile(ReadFileOutput::FileContent(FileContent {
            content: content.into(),
            content_concise: None,
            absolute_path: std::path::PathBuf::from(path),
            offset: None,
            limit: None,
            raw_output: raw_output.into(),
            total_lines,
            extracted_images: Vec::new(),
        })))
        .expect("read json")
    }

    fn bash_output(
        command: &str,
        output: &str,
        exit_code: i32,
        truncated: bool,
        signal: Option<&str>,
        timed_out: bool,
        output_file: &str,
        total_bytes: usize,
    ) -> Value {
        serde_json::to_value(ToolOutput::Bash(BashOutput {
            output: output.as_bytes().to_vec(),
            output_for_prompt: format!("exit: {exit_code}\n{output}"),
            exit_code,
            command: command.into(),
            truncated,
            signal: signal.map(str::to_string),
            timed_out,
            description: None,
            current_dir: "/repo".into(),
            output_file: output_file.into(),
            total_bytes,
            output_delta: None,
            was_bare_echo: false,
        }))
        .expect("bash json")
    }

    fn background_output(command: &str, output_file: &str, pid: Option<u32>) -> Value {
        serde_json::to_value(ToolOutput::BackgroundTaskStarted(
            BackgroundTaskStarted {
                task_id: "task-1".into(),
                task_type: "bash".into(),
                output_file: output_file.into(),
                status: "running".into(),
                command: command.into(),
                summary: "running".into(),
                retrieval_hint: String::new(),
                pre_formatted: None,
                pid,
            },
        ))
        .expect("background json")
    }
}
