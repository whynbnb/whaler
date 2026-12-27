use super::models::{AppConfig, EngineKind, Profile, RunSpec};
use crate::tf;
use std::fs;
use std::path::{Path, PathBuf};

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from(".whaler"))
        .join("whaler")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Directory containing Compose stacks created and managed by Whaler.
pub fn stacks_dir() -> PathBuf {
    config_dir().join("stacks")
}

/// Managed Compose file for a project created from Whaler.
pub fn stack_file(project: &str) -> PathBuf {
    stacks_dir().join(project).join("compose.yaml")
}

/// Validate a Compose project name (letters, digits, `-` and `_`, starting alphanumeric).
pub fn validate_stack_name(project: &str) -> Result<(), String> {
    let name = project.trim();
    if name.is_empty() {
        return Err(tf!("请填写应用栈名称"));
    }
    if name.len() > 63 {
        return Err(tf!("应用栈名称不能超过 63 个字符"));
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(tf!("请填写应用栈名称"));
    };
    if !first.is_ascii_alphanumeric()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(tf!(
            "应用栈名称只能包含字母、数字、连字符和下划线，且必须以字母或数字开头"
        ));
    }
    Ok(())
}

/// Write a Compose YAML file under the managed stacks directory.
pub fn write_stack_file(project: &str, yaml: &str) -> Result<PathBuf, String> {
    validate_stack_name(project)?;
    let dir = stacks_dir().join(project.trim());
    fs::create_dir_all(&dir).map_err(|e| tf!("无法创建应用栈目录 {}：{}", dir.display(), e))?;
    let path = dir.join("compose.yaml");
    fs::write(&path, yaml).map_err(|e| tf!("无法写入 Compose 文件：{}", e))?;
    Ok(path)
}

/// Resolve the first existing Compose config file from engine labels.
pub fn resolve_compose_file(config_files: &str, working_dir: &str) -> Option<PathBuf> {
    for raw in config_files.split(',') {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let path = Path::new(raw);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            Path::new(working_dir).join(path)
        };
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return AppConfig::default();
    };
    match serde_json::from_str::<AppConfig>(&text) {
        Ok(mut cfg) => {
            sanitize(&mut cfg);
            cfg
        }
        Err(e) => {
            eprintln!("[whaler] {}", tf!("配置文件解析失败，使用默认配置：{}", e));
            let backup = config_dir().join("config.invalid.json");
            let _ = fs::write(backup, text);
            AppConfig::default()
        }
    }
}

fn sanitize(cfg: &mut AppConfig) {
    if cfg.profiles.is_empty() {
        cfg.profiles = AppConfig::default().profiles;
    }
    for p in &mut cfg.profiles {
        if p.binary.trim().is_empty() {
            p.binary = p.kind.binary().to_string();
        }
    }
    if !cfg.profiles.iter().any(|p| p.id == cfg.active_profile) {
        cfg.active_profile = cfg
            .profiles
            .iter()
            .find(|p| p.enabled)
            .or_else(|| cfg.profiles.first())
            .map(|p| p.id.clone())
            .unwrap_or_default();
    }
    if cfg.refresh_secs != 0 && !(2..=120).contains(&cfg.refresh_secs) {
        cfg.refresh_secs = 5;
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| tf!("无法创建配置目录 {}：{}", dir.display(), e))?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), text).map_err(|e| tf!("无法写入配置：{}", e))
}

pub fn new_profile(name: &str, kind: EngineKind, binary: &str, args: &str) -> Profile {
    let id = format!(
        "{}-{}",
        match kind {
            EngineKind::Docker => "docker",
            EngineKind::Podman => "podman",
        },
        chrono::Utc::now().timestamp_millis()
    );
    let parsed_args = shell_words::split(args)
        .unwrap_or_else(|_| args.split_whitespace().map(|s| s.to_string()).collect());
    Profile {
        id,
        name: if name.trim().is_empty() {
            tf!("{} 连接", kind.display())
        } else {
            name.trim().to_string()
        },
        kind,
        binary: if binary.trim().is_empty() {
            kind.binary().to_string()
        } else {
            binary.trim().to_string()
        },
        args: parsed_args,
        enabled: true,
    }
}

pub fn new_preset(name: &str, description: &str, spec: RunSpec) -> super::models::Preset {
    super::models::Preset {
        id: format!("tpl-{}", chrono::Utc::now().timestamp_millis()),
        name: if name.trim().is_empty() {
            spec.image.clone()
        } else {
            name.trim().to_string()
        },
        description: description.trim().to_string(),
        spec,
        builtin: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_creation_parses_args() {
        let p = new_profile("Prod", EngineKind::Docker, "", "--context prod --tlsverify");
        assert_eq!(p.binary, "docker");
        assert_eq!(p.args, vec!["--context", "prod", "--tlsverify"]);
        assert!(p.id.starts_with("docker-"));
    }

    #[test]
    fn legacy_config_defaults_theme_and_language() {
        let legacy = r#"{
            "profiles": [{"id":"docker-local","name":"Local Docker","kind":"docker","binary":"docker","args":[],"enabled":true}],
            "active_profile": "docker-local",
            "refresh_secs": 5,
            "presets": []
        }"#;
        let cfg: AppConfig = serde_json::from_str(legacy).unwrap();
        assert_eq!(cfg.theme, crate::theme::ThemeMode::System);
        assert_eq!(cfg.language, crate::i18n::LanguageMode::System);

        let explicit = r#"{
            "profiles": [{"id":"docker-local","name":"Local Docker","kind":"docker","binary":"docker","args":[],"enabled":true}],
            "active_profile": "docker-local",
            "refresh_secs": 5,
            "presets": [],
            "theme": "light",
            "language": "en"
        }"#;
        let cfg: AppConfig = serde_json::from_str(explicit).unwrap();
        assert_eq!(cfg.theme, crate::theme::ThemeMode::Light);
        assert_eq!(cfg.language, crate::i18n::LanguageMode::En);
    }

    #[test]
    fn sanitize_fixes_broken_state() {
        let mut cfg = AppConfig::default();
        cfg.active_profile = "missing".into();
        cfg.profiles[0].binary = "".into();
        cfg.refresh_secs = 1;
        sanitize(&mut cfg);
        assert_eq!(cfg.active_profile, "docker-local");
        assert_eq!(cfg.profiles[0].binary, "docker");
        assert_eq!(cfg.refresh_secs, 5);
    }
}
