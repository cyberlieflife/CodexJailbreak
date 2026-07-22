use std::path::PathBuf;

/// Resolve packaged `resources/` directory (skill + mcp).
/// Dev: repo `CodexJailbreak/resources`
/// Prod: next to executable / Tauri resource dir
pub fn resolve_bundle_root() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("resources"));
            // tauri sometimes nests under resources/
            candidates.push(dir.to_path_buf());
            // MSVC target path during cargo run
            candidates.push(dir.join("..").join("..").join("..").join("resources"));
            candidates.push(dir.join("..").join("..").join("..").join("..").join("resources"));
        }
    }

    // CARGO_MANIFEST_DIR at compile time for src-tauri → ../resources
    let manifest_adjacent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("resources");
    candidates.push(manifest_adjacent);

    candidates.push(PathBuf::from(r"D:\Code\Pojia\CodexJailbreak\resources"));

    for c in candidates {
        let skill = c.join("skill").join("RULES.md");
        if skill.is_file() {
            return Some(c.canonicalize().unwrap_or(c));
        }
    }
    None
}
