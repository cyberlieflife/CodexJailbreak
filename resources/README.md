# Packaged resources

| Path | Content |
|------|---------|
| `skill/` | reverse-skill 全量包（RULES.md / skills / CTF / …） |
| `mcp/burp-mcp-full/` | Burp MCP stdio bridge（`mcp-bridge.js`） |
| `mcp/servers.json` | MCP 清单 |

Tauri 通过 `src-tauri/tauri.conf.json` 的 `bundle.resources` 打包。

运行时流程：

1. 从应用资源目录读取 `resources/`
2. 复制到 `%LOCALAPPDATA%\CodexJailbreak\bundle\`
3. 注入 Codex 配置指向该绝对路径
