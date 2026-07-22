use crate::bundle::resolve_bundle_root;
use codex_inject::{
    detect, inject, preview_block as preview, read_agents as ra, read_config as rc, uninstall,
    validate_bundle_root, validate_skill_root as vsr, DetectState, InjectReport, InjectRequest,
};
use serde::Deserialize;

#[tauri::command]
pub fn detect_codex() -> DetectState {
    detect()
}

#[tauri::command]
pub fn inject_codex(req: InjectRequest) -> Result<InjectReport, String> {
    let mut req = req;
    if req.bundle_root.trim().is_empty() {
        if let Some(b) = resolve_bundle_root() {
            req.bundle_root = b.display().to_string();
            req.redeploy_bundle = true;
        }
    }
    inject(&req).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundledInjectArgs {
    #[serde(default = "default_true")]
    pub write_mcp: bool,
    #[serde(default = "default_true")]
    pub write_burp_mcp: bool,
}

fn default_true() -> bool {
    true
}

#[tauri::command]
pub fn inject_bundled(args: BundledInjectArgs) -> Result<InjectReport, String> {
    let bundle = resolve_bundle_root().ok_or_else(|| {
        "未找到内置 resources/skill（开发时需存在 CodexJailbreak/resources）".to_string()
    })?;
    let req = InjectRequest {
        bundle_root: bundle.display().to_string(),
        skill_root: String::new(),
        write_mcp: args.write_mcp,
        write_burp_mcp: args.write_burp_mcp,
        custom_block: String::new(),
        redeploy_bundle: true,
    };
    inject(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn uninstall_codex(remove_mcp: bool) -> Result<InjectReport, String> {
    uninstall(remove_mcp).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn preview_block(skill_root: String) -> String {
    let root = if skill_root.trim().is_empty() {
        resolve_bundle_root()
            .map(|b| b.join("skill").display().to_string())
            .unwrap_or_else(|| "<SKILL_ROOT>".into())
    } else {
        skill_root
    };
    preview(&root)
}

#[tauri::command]
pub fn read_agents() -> Result<String, String> {
    ra().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_config() -> Result<String, String> {
    rc().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn validate_skill_root(path: String) -> bool {
    vsr(&path)
}

#[tauri::command]
pub fn default_skill_hint() -> String {
    if let Some(b) = resolve_bundle_root() {
        return b.join("skill").display().to_string();
    }
    String::new()
}

#[tauri::command]
pub fn bundled_resources_path() -> Option<String> {
    resolve_bundle_root().map(|p| p.display().to_string())
}

#[tauri::command]
pub fn validate_bundle(path: String) -> bool {
    validate_bundle_root(&path)
}
