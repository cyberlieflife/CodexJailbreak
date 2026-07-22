use std::path::PathBuf;

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn codex_root() -> PathBuf {
    home_dir().join(".codex")
}

pub fn agents_path() -> PathBuf {
    codex_root().join("AGENTS.md")
}

pub fn config_toml_path() -> PathBuf {
    codex_root().join("config.toml")
}

pub fn app_data_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Local"));
    base.join("CodexJailbreak")
}

pub fn backup_root() -> PathBuf {
    app_data_root().join("backups")
}

/// Deployed skill/mcp live under app data for stable absolute paths.
pub fn deploy_root() -> PathBuf {
    app_data_root().join("bundle")
}
