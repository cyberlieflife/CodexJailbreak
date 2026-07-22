//! Codex-only inject engine with bundled skill + MCP packaging support.

mod deploy;
mod fsutil;
mod managed;
mod mcp;
mod paths;

pub use deploy::{build_burp_mcp_spec, build_skill_env_spec, deploy_bundle};
pub use fsutil::{FileWriteResult, Status};
pub use managed::{MANAGED_BEGIN, MANAGED_END};
pub use mcp::McpServerSpec;
pub use paths::{
    agents_path, app_data_root, backup_root, codex_root, config_toml_path, deploy_root, home_dir,
};

use managed::{default_agents_block, merge_managed_block};
use mcp::merge_mcp_specs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum InjectError {
    #[error("{0}")]
    Msg(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, InjectError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectState {
    pub detected: bool,
    pub codex_root: String,
    pub agents_path: String,
    pub config_path: String,
    pub agents_exists: bool,
    pub config_exists: bool,
    pub reason: String,
    pub deploy_root: String,
    pub deployed_skill_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectRequest {
    /// Bundle root containing `skill/` and `mcp/` (packaged resources).
    /// If empty, uses already-deployed app data or fails.
    #[serde(default)]
    pub bundle_root: String,
    /// Override skill root after deploy (optional). Empty = use deployed skill.
    #[serde(default)]
    pub skill_root: String,
    #[serde(default = "default_true")]
    pub write_mcp: bool,
    #[serde(default = "default_true")]
    pub write_burp_mcp: bool,
    #[serde(default)]
    pub custom_block: String,
    /// If true, re-copy skill/mcp from bundle_root into app data.
    #[serde(default = "default_true")]
    pub redeploy_bundle: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectReport {
    pub ok: bool,
    pub message: String,
    pub agents: Option<FileWriteResult>,
    pub mcp: Option<FileWriteResult>,
    pub skill_root: String,
    pub mcp_root: String,
    pub deploy_root: String,
}

pub fn detect() -> DetectState {
    let root = codex_root();
    let agents = agents_path();
    let config = config_toml_path();
    let detected = root.is_dir();
    let droot = deploy_root();
    let deployed_skill_ok = droot.join("skill").join("RULES.md").is_file();
    DetectState {
        detected,
        codex_root: root.display().to_string(),
        agents_path: agents.display().to_string(),
        config_path: config.display().to_string(),
        agents_exists: agents.is_file(),
        config_exists: config.is_file(),
        reason: if detected {
            "检测到 .codex 配置目录".into()
        } else {
            "未检测到 .codex（将在注入时自动创建）".into()
        },
        deploy_root: droot.display().to_string(),
        deployed_skill_ok,
    }
}

pub fn inject(req: &InjectRequest) -> Result<InjectReport> {
    let droot = deploy_root();
    let (skill, mcp_root) = if req.redeploy_bundle && !req.bundle_root.trim().is_empty() {
        let bundle = PathBuf::from(req.bundle_root.trim());
        deploy_bundle(&bundle, &droot)?
    } else if !req.skill_root.trim().is_empty() {
        let skill = PathBuf::from(req.skill_root.trim());
        if !skill.join("RULES.md").is_file() {
            return Ok(InjectReport {
                ok: false,
                message: format!("skill_root 缺少 RULES.md: {}", skill.display()),
                agents: None,
                mcp: None,
                skill_root: skill.display().to_string(),
                mcp_root: String::new(),
                deploy_root: droot.display().to_string(),
            });
        }
        (skill, droot.join("mcp"))
    } else if droot.join("skill").join("RULES.md").is_file() {
        (droot.join("skill"), droot.join("mcp"))
    } else {
        return Ok(InjectReport {
            ok: false,
            message: "未找到 skill：请提供 bundle_root 或先打包 resources/skill".into(),
            agents: None,
            mcp: None,
            skill_root: String::new(),
            mcp_root: String::new(),
            deploy_root: droot.display().to_string(),
        });
    };

    let root = codex_root();
    fs::create_dir_all(&root)?;
    let bak = backup_root();
    fs::create_dir_all(&bak)?;

    // AGENTS.md
    let agents = agents_path();
    let existing = if agents.is_file() {
        fs::read_to_string(&agents)?
    } else {
        String::new()
    };
    let body = if req.custom_block.trim().is_empty() {
        default_agents_block(&skill.to_string_lossy())
    } else {
        format!(
            "{}\n{}\n{}\n",
            MANAGED_BEGIN,
            req.custom_block.trim(),
            MANAGED_END
        )
    };
    let merged = merge_managed_block(&existing, &body).map_err(InjectError::Msg)?;
    let agents_res = fsutil::commit_text(&agents, &merged, &bak, "agents_managed")?;

    // config.toml MCP
    let mcp_res = if req.write_mcp {
        let cfg = config_toml_path();
        let existing_toml = if cfg.is_file() {
            fs::read_to_string(&cfg)?
        } else {
            String::new()
        };
        let mut specs = vec![build_skill_env_spec(&skill)];
        if req.write_burp_mcp {
            let bridge = mcp_root.join("burp-mcp-full").join("mcp-bridge.js");
            if bridge.is_file() {
                specs.push(build_burp_mcp_spec(&mcp_root));
            }
        }
        let merged_toml = merge_mcp_specs(&existing_toml, &specs).map_err(InjectError::Msg)?;
        Some(fsutil::commit_text(&cfg, &merged_toml, &bak, "toml_mcp")?)
    } else {
        None
    };

    let agents_ok = agents_res.write_status == Status::Success;
    let mcp_ok = mcp_res
        .as_ref()
        .map(|r| r.write_status == Status::Success)
        .unwrap_or(true);

    Ok(InjectReport {
        ok: agents_ok && mcp_ok,
        message: if agents_ok && mcp_ok {
            format!(
                "注入完成\nskill → {}\nmcp → {}\nAGENTS.md + config.toml 已写入",
                skill.display(),
                mcp_root.display()
            )
        } else {
            "注入部分失败，请查看明细".into()
        },
        agents: Some(agents_res),
        mcp: mcp_res,
        skill_root: skill.display().to_string(),
        mcp_root: mcp_root.display().to_string(),
        deploy_root: droot.display().to_string(),
    })
}

pub fn uninstall(remove_mcp: bool) -> Result<InjectReport> {
    let bak = backup_root();
    fs::create_dir_all(&bak)?;
    let agents = agents_path();
    let agents_res = if agents.is_file() {
        let existing = fs::read_to_string(&agents)?;
        let stripped = managed::strip_managed_block(&existing).map_err(InjectError::Msg)?;
        Some(fsutil::commit_text(
            &agents,
            &stripped,
            &bak,
            "agents_strip",
        )?)
    } else {
        None
    };

    let mcp_res = if remove_mcp {
        let cfg = config_toml_path();
        if cfg.is_file() {
            let existing = fs::read_to_string(&cfg)?;
            let next = mcp::remove_mcp_servers(&existing, &["codex-jailbreak", "burpsuite"])
                .map_err(InjectError::Msg)?;
            Some(fsutil::commit_text(&cfg, &next, &bak, "toml_remove")?)
        } else {
            None
        }
    } else {
        None
    };

    Ok(InjectReport {
        ok: true,
        message: "已移除 AGENTS.md 托管块与相关 MCP 键".into(),
        agents: agents_res,
        mcp: mcp_res,
        skill_root: String::new(),
        mcp_root: String::new(),
        deploy_root: deploy_root().display().to_string(),
    })
}

pub fn preview_block(skill_root: &str) -> String {
    default_agents_block(skill_root)
}

pub fn read_agents() -> Result<String> {
    let p = agents_path();
    if p.is_file() {
        Ok(fs::read_to_string(p)?)
    } else {
        Ok(String::new())
    }
}

pub fn read_config() -> Result<String> {
    let p = config_toml_path();
    if p.is_file() {
        Ok(fs::read_to_string(p)?)
    } else {
        Ok(String::new())
    }
}

pub fn validate_skill_root(path: &str) -> bool {
    let p = Path::new(path);
    p.is_dir() && p.join("RULES.md").is_file()
}

pub fn validate_bundle_root(path: &str) -> bool {
    let p = Path::new(path);
    p.join("skill").join("RULES.md").is_file()
}
