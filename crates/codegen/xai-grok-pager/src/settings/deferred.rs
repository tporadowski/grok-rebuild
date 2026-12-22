//! Appearance and mouse values the sandbox could not write to `config.toml`.
//! The file lives under `sessions/`, which strict can still write. The next
//! process applies it before the sandbox starts.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::SettingValue;

const FILE_NAME: &str = "pending-ui-settings.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum QueuedValue {
    Bool(bool),
    String(String),
    Enum(String),
    Int(i64),
}

impl QueuedValue {
    fn from_setting(value: &SettingValue) -> Self {
        match value {
            SettingValue::Bool(value) => Self::Bool(*value),
            SettingValue::String(value) => Self::String(value.clone()),
            SettingValue::Enum(value) => Self::Enum((*value).to_owned()),
            SettingValue::Int(value) => Self::Int(*value),
        }
    }

    pub(crate) fn into_setting(self) -> SettingValue {
        match self {
            Self::Bool(value) => SettingValue::Bool(value),
            Self::String(value) => SettingValue::String(value),
            Self::Enum(value) => SettingValue::Enum(Box::leak(value.into_boxed_str())),
            Self::Int(value) => SettingValue::Int(value),
        }
    }
}

pub(crate) fn queue_path() -> PathBuf {
    xai_grok_config::grok_home()
        .join("sessions")
        .join(FILE_NAME)
}

pub(crate) fn remember(path: &Path, key: &str, value: &SettingValue) -> Result<(), String> {
    let mut queued = read_queue(path)?.unwrap_or_default();
    queued.insert(key.to_owned(), encode(&QueuedValue::from_setting(value)));
    write_queue(path, &queued)
}

pub(crate) fn take(path: &Path) -> Result<Vec<(String, QueuedValue)>, String> {
    let Some(queued) = read_queue(path)? else {
        return Ok(Vec::new());
    };
    if path.exists() {
        std::fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    let mut out = Vec::new();
    for (key, raw) in queued {
        let Some(value) = decode(&raw) else {
            continue;
        };
        out.push((key, value));
    }
    Ok(out)
}

fn encode(value: &QueuedValue) -> serde_json::Value {
    match value {
        QueuedValue::Bool(value) => serde_json::json!({ "bool": value }),
        QueuedValue::String(value) => serde_json::json!({ "string": value }),
        QueuedValue::Enum(value) => serde_json::json!({ "enum": value }),
        QueuedValue::Int(value) => serde_json::json!({ "int": value }),
    }
}

fn decode(raw: &serde_json::Value) -> Option<QueuedValue> {
    if let Some(value) = raw.get("bool").and_then(serde_json::Value::as_bool) {
        return Some(QueuedValue::Bool(value));
    }
    if let Some(value) = raw.get("string").and_then(serde_json::Value::as_str) {
        return Some(QueuedValue::String(value.to_owned()));
    }
    if let Some(value) = raw.get("enum").and_then(serde_json::Value::as_str) {
        return Some(QueuedValue::Enum(value.to_owned()));
    }
    if let Some(value) = raw.get("int").and_then(serde_json::Value::as_i64) {
        return Some(QueuedValue::Int(value));
    }
    None
}

fn read_queue(path: &Path) -> Result<Option<BTreeMap<String, serde_json::Value>>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if text.trim().is_empty() {
        return Ok(Some(BTreeMap::new()));
    }
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| error.to_string())
}

fn write_queue(path: &Path, queued: &BTreeMap<String, serde_json::Value>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let body = serde_json::to_string(queued).map_err(|error| error.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body).map_err(|error| error.to_string())?;
    std::fs::rename(&tmp, path).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("grok-pending-ui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(FILE_NAME)
    }

    #[test]
    fn a_later_value_replaces_the_queued_one_and_take_clears_the_file() {
        let path = path("replace");
        remember(&path, "theme", &SettingValue::Enum("grokday")).unwrap();
        remember(&path, "theme", &SettingValue::Enum("groknight")).unwrap();
        remember(&path, "scroll_speed", &SettingValue::Int(20)).unwrap();
        let queued = take(&path).unwrap();
        assert_eq!(
            queued,
            vec![
                ("scroll_speed".to_owned(), QueuedValue::Int(20)),
                (
                    "theme".to_owned(),
                    QueuedValue::Enum("groknight".to_owned())
                ),
            ]
        );
        assert!(!path.exists());
        assert!(take(&path).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn appearance_and_mouse_stay_when_the_config_write_is_blocked() {
        let registry = crate::settings::SettingsRegistry::defaults();
        assert!(registry.stays_when_config_write_is_blocked("theme"));
        assert!(registry.stays_when_config_write_is_blocked("scroll_speed"));
        assert!(!registry.stays_when_config_write_is_blocked("permission_mode"));
    }
}
