# CodexJailbreak

**CodexJailbreak** is a small desktop app for Windows that one-click injects a local skill router and optional MCP servers into [Codex CLI](https://github.com/openai/codex).

Built with **Rust + Tauri 2 + React**.

## What it does

1. Deploys a bundled skill pack and MCP assets to your machine  
2. Merges a managed block into `~/.codex/AGENTS.md`  
3. Optionally updates `~/.codex/config.toml` MCP servers  
4. Backs up previous files before writing  
5. Can uninstall the managed block and related MCP keys  

It does **not** install third-party tools, start MCP processes, or phone home.

## Features

- One-click inject / uninstall UI  
- Managed markdown markers (`BEGIN/END CODEX-JAILBREAK`) — idempotent merge  
- Structured TOML MCP merge (`toml_edit`) without wiping user tables  
- Atomic write + readback  
- Portable layout: skill + Burp MCP bridge packaged as app resources  

## Targets

| Item | Path |
|------|------|
| Rules | `%USERPROFILE%\.codex\AGENTS.md` |
| MCP | `%USERPROFILE%\.codex\config.toml` |
| Deployed bundle | `%LOCALAPPDATA%\CodexJailbreak\bundle\{skill,mcp}` |
| Backups | `%LOCALAPPDATA%\CodexJailbreak\backups` |

## Project layout

```text
CodexJailbreak/
├── crates/codex-inject/   # inject engine
├── src-tauri/             # Tauri shell + IPC
├── ui/                    # React UI
└── resources/
    ├── skill/             # skill pack (RULES.md, skills, …)
    └── mcp/               # MCP assets (e.g. burp-mcp-full)
```

## Requirements

- Windows 10/11 x64  
- [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)  
- For development: Rust (MSVC), Node.js 18+, `cargo install tauri-cli --version "^2"`  

## Develop

```powershell
# If PowerShell blocks npm.ps1:
#   npm.cmd install
# or: Set-ExecutionPolicy -Scope CurrentUser RemoteSigned

cd ui
npm.cmd install
npm.cmd run dev

# another terminal
cd ..
cargo tauri dev
```

## Build

```powershell
cargo tauri build
```

Outputs:

- `target/release/codex-jailbreak.exe`  
- `target/release/resources/` (bundled skill + mcp)  
- NSIS installer under `target/release/bundle/nsis/` (if NSIS packaging succeeds)  

Portable run: keep `codex-jailbreak.exe` next to the `resources/` folder.

## IPC (Tauri)

| Command | Description |
|---------|-------------|
| `inject_bundled` | Deploy package + inject Codex config |
| `uninstall_codex` | Remove managed block / MCP keys |
| `preview_block` | Preview AGENTS managed block |
| `read_agents` / `read_config` | Read current Codex files |
| `detect_codex` | Detect `.codex` presence (API still available) |

## License

MIT — see [LICENSE](./LICENSE).

## Disclaimer

Only use this tool on machines you own or administer, and only with skill packs and MCP endpoints you trust. Authorized security research only.
