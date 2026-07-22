mod bundle;
mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::detect_codex,
            commands::inject_codex,
            commands::inject_bundled,
            commands::uninstall_codex,
            commands::preview_block,
            commands::read_agents,
            commands::read_config,
            commands::validate_skill_root,
            commands::default_skill_hint,
            commands::bundled_resources_path,
            commands::validate_bundle,
        ])
        .run(tauri::generate_context!())
        .expect("error while running CodexJailbreak");
}
