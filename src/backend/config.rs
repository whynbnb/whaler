use super::models::{AppConfig, EngineKind, Profile, RunSpec};
use std::fs;
use std::path::PathBuf;

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from(".whaler"))
        .join("whaler")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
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
            eprintln!("[whaler] 配置文件解析失败，使用默认配置：{e}");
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
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建配置目录 {}：{e}", dir.display()))?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), text).map_err(|e| format!("无法写入配置：{e}"))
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
            format!("{} 连接", kind.display())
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
