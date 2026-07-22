use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Success,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileWriteResult {
    pub target: String,
    pub backup: Option<String>,
    pub write_status: Status,
    pub verification: String,
    pub write_method: String,
    pub original_sha256: Option<String>,
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    let written = fs::read(&tmp)?;
    if written != data {
        let _ = fs::remove_file(&tmp);
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "readback mismatch",
        ));
    }
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(tmp, path)
}

pub fn commit_text(
    target: &Path,
    content: &str,
    backup_dir: &Path,
    write_method: &str,
) -> std::io::Result<FileWriteResult> {
    fs::create_dir_all(backup_dir)?;
    let (backup, original_sha256) = if target.exists() {
        let hash = sha256_file(target)?;
        let name = target
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        let dest = backup_dir.join(format!(
            "{name}.{}.bak",
            chrono_like_stamp()
        ));
        fs::copy(target, &dest)?;
        (Some(dest.display().to_string()), Some(hash))
    } else {
        (None, None)
    };

    write_atomic(target, content.as_bytes())?;
    let ok = target.is_file() && !sha256_file(target)?.is_empty();
    Ok(FileWriteResult {
        target: target.display().to_string(),
        backup,
        write_status: if ok { Status::Success } else { Status::Failed },
        verification: if ok { "ok".into() } else { "failed".into() },
        write_method: write_method.into(),
        original_sha256,
    })
}

fn chrono_like_stamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    t.to_string()
}

// silence unused PathBuf in some builds
#[allow(dead_code)]
fn _p() -> PathBuf {
    PathBuf::new()
}
