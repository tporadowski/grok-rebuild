//! Shared parser for an auth command's stdout.
//!
//! [`super::external_auth`] (session auth) and [`super::auth_provider`] (the per-model provider mint) each run a command that prints a bearer token.
//! Both parse the command's stdout here.

use chrono::Datelike;

#[derive(serde::Deserialize)]
pub struct ExternalAuthOutput {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u64>,
    /// An xAI issuer marks the credential as first-party (see [`crate::GrokAuth::is_xai_auth`]).
    #[serde(default)]
    pub issuer: Option<String>,
}

/// A bearer must be a single line: reject control characters (including an interior newline) so a malformed token can never reach an HTTP header.
/// Failing here is clearer than relying on the HTTP layer to reject it later.
fn reject_control_chars(token: &str) -> anyhow::Result<()> {
    if token.contains(char::is_control) {
        anyhow::bail!("token contains control characters");
    }
    Ok(())
}

/// `now + secs`, or `None` on overflow.
pub fn expiry_after_seconds(secs: u64) -> Option<chrono::DateTime<chrono::Utc>> {
    let secs = i64::try_from(secs).ok()?;
    expiry_after_signed_seconds(secs)
}

/// `Utc::now() + secs`, or `None` when the duration or the date cannot be represented.
pub fn expiry_after_signed_seconds(secs: i64) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::Utc::now().checked_add_signed(chrono::Duration::try_seconds(secs)?)
}

/// RFC3339 when the year fits that format. A farther date is the unix timestamp, so login does not panic.
pub fn format_expires_at(at: chrono::DateTime<chrono::Utc>) -> String {
    if (0..=9999).contains(&at.year()) {
        at.to_rfc3339()
    } else {
        at.timestamp().to_string()
    }
}

pub struct ParsedTokenOutput {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub issuer: Option<String>,
}

/// Exit 127 is the status a shell reports when it cannot exec the command it was asked to run.
fn nonzero_status_message(status: &std::process::ExitStatus) -> String {
    if status.code() == Some(127) {
        format!("exited with {status}. The shell could not find or start the command.")
    } else {
        format!("exited with {status}")
    }
}

/// Accepts a bare token or JSON `{access_token, expires_in, issuer, ...}`.
/// A non-zero exit, non-UTF-8 or empty stdout, an empty `access_token`, or JSON-object output that is not a valid token payload are all errors.
/// Exit status 127 is the shell failing to find or start the command.
/// A malformed mint fails closed instead of putting garbage on the wire.
pub fn parse_token_output(output: &std::process::Output) -> anyhow::Result<ParsedTokenOutput> {
    if !output.status.success() {
        anyhow::bail!("{}", nonzero_status_message(&output.status));
    }
    let stdout = std::str::from_utf8(&output.stdout)
        .map_err(|_| anyhow::anyhow!("produced non-UTF-8 output on stdout"))?
        .trim();
    if stdout.is_empty() {
        anyhow::bail!("produced no output on stdout");
    }

    // Output that starts with `{` is meant to be a token payload: require it to parse and carry a non-empty access_token
    // Anything else is a bare token, since JWTs and opaque tokens never start with `{`
    // This way an error object like `{"error":"expired"}` can never be mistaken for a bearer
    if stdout.starts_with('{') {
        let parsed: ExternalAuthOutput = serde_json::from_str(stdout)
            .map_err(|e| anyhow::anyhow!("produced JSON that is not a token payload: {e}"))?;
        let access_token = parsed.access_token.trim().to_owned();
        if access_token.is_empty() {
            anyhow::bail!("produced JSON with an empty access_token");
        }
        reject_control_chars(&access_token)?;
        tracing::debug!(
            has_refresh_token = parsed.refresh_token.is_some(),
            expires_in = ?parsed.expires_in,
            issuer = ?parsed.issuer,
            "auth: parsed external provider output as JSON"
        );
        return Ok(ParsedTokenOutput {
            access_token,
            refresh_token: parsed.refresh_token,
            expires_at: parsed.expires_in.and_then(expiry_after_seconds),
            issuer: parsed
                .issuer
                .map(|i| i.trim().to_owned())
                .filter(|i| !i.is_empty()),
        });
    }

    reject_control_chars(stdout)?;
    tracing::debug!(
        stdout_len = stdout.len(),
        "auth: treating output as bare token"
    );
    Ok(ParsedTokenOutput {
        access_token: stdout.to_owned(),
        refresh_token: None,
        expires_at: None,
        issuer: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    #[test]
    fn expiry_after_seconds_returns_none_on_overflow() {
        assert_eq!(expiry_after_seconds(u64::MAX), None);
        assert_eq!(expiry_after_seconds(u64::try_from(i64::MAX).unwrap()), None);
        assert_eq!(expiry_after_signed_seconds(i64::MIN), None);
        assert!(expiry_after_seconds(3600).is_some());
    }

    #[test]
    fn format_expires_at_does_not_panic_outside_rfc3339() {
        let far = chrono::DateTime::from_timestamp(400_000_000_000, 0).expect("in chrono range");
        assert!(far.year() > 9999);
        let text = format_expires_at(far);
        assert_eq!(text, far.timestamp().to_string());
        let soon = expiry_after_seconds(60).expect("one minute fits");
        assert!(format_expires_at(soon).contains('T'));
    }

    /// The provider path reads `refresh_token`, which the bare-token fallback cannot carry; only JSON output does.
    #[test]
    fn parse_token_output_reads_refresh_token_from_json_only() {
        let ok = |stdout: &str| std::process::Output {
            status: std::process::Command::new("true").status().unwrap(),
            stdout: stdout.as_bytes().to_vec(),
            stderr: vec![],
        };

        let parsed =
            parse_token_output(&ok(r#"{"access_token":"a","refresh_token":"r"}"#)).unwrap();
        assert_eq!(parsed.access_token, "a");
        assert_eq!(parsed.refresh_token.as_deref(), Some("r"));

        assert_eq!(parse_token_output(&ok("bare")).unwrap().refresh_token, None);
    }

    /// JSON-shaped output must be a valid, non-empty token payload; a botched or error payload fails closed instead of going on the wire as a bearer.
    #[test]
    fn parse_token_output_rejects_invalid_json_payloads() {
        let ok = |stdout: &str| std::process::Output {
            status: std::process::Command::new("true").status().unwrap(),
            stdout: stdout.as_bytes().to_vec(),
            stderr: vec![],
        };

        assert!(parse_token_output(&ok(r#"{"access_token":""}"#)).is_err());
        assert!(parse_token_output(&ok(r#"{"access_token":"   "}"#)).is_err());
        assert!(parse_token_output(&ok(r#"{"error":"expired"}"#)).is_err());
        assert!(parse_token_output(&ok("{not valid json}")).is_err());

        // A JSON payload's access_token is trimmed of surrounding whitespace.
        let parsed = parse_token_output(&ok("{\"access_token\":\" tok \"}")).unwrap();
        assert_eq!(parsed.access_token, "tok");

        // An interior control character is rejected on both paths, so a malformed token can never reach an HTTP header
        assert!(parse_token_output(&ok("{\"access_token\":\"tok\\ninjected\"}")).is_err());
        assert!(parse_token_output(&ok("tok\ninjected")).is_err());
    }

    /// A shell that cannot exec the configured command exits 127. That failure names the cause.
    /// Another nonzero status stays the status alone.
    #[test]
    fn parse_token_output_explains_shell_exit_127() {
        let missing = std::process::Command::new("sh")
            .args(["-c", "/nonexistent/grok-v101-x03-binary"])
            .output()
            .expect("sh runs");
        assert_eq!(missing.status.code(), Some(127));
        let msg = match parse_token_output(&missing) {
            Err(err) => err.to_string(),
            Ok(_) => panic!("exit 127 must fail the parse"),
        };
        assert!(
            msg.contains("exit status: 127"),
            "status must stay in the error, got {msg}"
        );
        assert!(
            msg.contains("The shell could not find or start the command."),
            "got {msg}"
        );

        let other = std::process::Command::new("sh")
            .args(["-c", "exit 1"])
            .output()
            .expect("sh runs");
        assert_eq!(other.status.code(), Some(1));
        let msg = match parse_token_output(&other) {
            Err(err) => err.to_string(),
            Ok(_) => panic!("exit 1 must fail the parse"),
        };
        assert!(msg.contains("exited with"), "got {msg}");
        assert!(
            !msg.contains("could not find or start"),
            "a real nonzero exit is the command's own status, got {msg}"
        );
    }
}
