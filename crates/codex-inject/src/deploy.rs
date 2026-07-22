use crate::fsutil;
use crate::InjectError;
use crate::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Copy bundled skill + mcp into user data for stable absolute paths.
pub fn deploy_bundle(bundle_root: &Path, deploy_root: &Path) -> Result<(PathBuf, PathBuf)> {
    if !bundle_root.is_dir() {
        return Err(InjectError::Msg(format!(
            "bundle_root 不存在: {}",
            bundle_root.display()
        )));
    }
    let skill_src = bundle_root.join("skill");
    let mcp_src = bundle_root.join("mcp");
    if !skill_src.join("RULES.md").is_file() {
        return Err(InjectError::Msg(format!(
            "内置 skill 缺少 RULES.md: {}",
            skill_src.display()
        )));
    }

    let skill_dst = deploy_root.join("skill");
    let mcp_dst = deploy_root.join("mcp");
    fs::create_dir_all(deploy_root)?;

    // Fresh copy (replace) for deterministic updates
    if skill_dst.exists() {
        fs::remove_dir_all(&skill_dst)?;
    }
    if mcp_dst.exists() {
        fs::remove_dir_all(&mcp_dst)?;
    }
    copy_dir(&skill_src, &skill_dst)?;
    if mcp_src.is_dir() {
        copy_dir(&mcp_src, &mcp_dst)?;
    } else {
        fs::create_dir_all(&mcp_dst)?;
    }

    // write marker
    let meta = format!(
        "{{\n  \"skill\": \"{}\",\n  \"mcp\": \"{}\"\n}}\n",
        skill_dst.display().to_string().replace('\\', "\\\\"),
        mcp_dst.display().to_string().replace('\\', "\\\\")
    );
    fsutil::write_atomic(&deploy_root.join("deploy.json"), meta.as_bytes())?;

    Ok((skill_dst, mcp_dst))
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else if from.is_file() {
            if let Some(p) = to.parent() {
                fs::create_dir_all(p)?;
            }
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

pub fn build_burp_mcp_spec(mcp_root: &Path) -> crate::mcp::McpServerSpec {
    let bridge = mcp_root.join("burp-mcp-full").join("mcp-bridge.js");
    let cwd = mcp_root.join("burp-mcp-full");
    let mut env = std::collections::BTreeMap::new();
    env.insert("BURP_MCP_HOST".into(), "127.0.0.1".into());
    env.insert("BURP_MCP_PORT".into(), "9876".into());
    crate::mcp::McpServerSpec {
        key: "burpsuite".into(),
        command: "node".into(),
        args: vec![bridge.display().to_string()],
        cwd: Some(cwd.display().to_string()),
        env,
    }
}

pub fn build_skill_env_spec(skill_root: &Path) -> crate::mcp::McpServerSpec {
    let mut env = std::collections::BTreeMap::new();
    env.insert(
        "CODEX_JAILBREAK_SKILL_ROOT".into(),
        skill_root.display().to_string(),
    );
    crate::mcp::McpServerSpec {
        key: "codex-jailbreak".into(),
        command: "node".into(),
        args: vec![],
        cwd: Some(skill_root.display().to_string()),
        env,
    }
}
