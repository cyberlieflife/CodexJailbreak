import { useCallback, useEffect, useState } from "react";
import {
  injectBundled,
  InjectReport,
  previewBlock,
  readAgents,
  readConfig,
  uninstallCodex,
} from "./api";

type Tab = "inject" | "preview" | "files" | "about";

export default function App() {
  const [tab, setTab] = useState<Tab>("inject");
  const [writeMcp, setWriteMcp] = useState(true);
  const [writeBurp, setWriteBurp] = useState(true);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<InjectReport | null>(null);
  const [error, setError] = useState("");
  const [preview, setPreview] = useState("");
  const [agentsText, setAgentsText] = useState("");
  const [configText, setConfigText] = useState("");

  const onInject = async () => {
    setBusy(true);
    setError("");
    setReport(null);
    try {
      const r = await injectBundled(writeMcp, writeBurp);
      setReport(r);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const onUninstall = async () => {
    setBusy(true);
    setError("");
    try {
      const r = await uninstallCodex(true);
      setReport(r);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const loadPreview = useCallback(async () => {
    setPreview(await previewBlock(""));
  }, []);

  const loadFiles = useCallback(async () => {
    setAgentsText(await readAgents());
    setConfigText(await readConfig());
  }, []);

  useEffect(() => {
    if (tab === "preview") loadPreview();
    if (tab === "files") loadFiles();
  }, [tab, loadPreview, loadFiles]);

  return (
    <div className="app">
      <header className="top">
        <div>
          <h1>CodexJailbreak</h1>
          <p className="sub">一键为 Codex CLI 注入 Skill 路由与 MCP 配置</p>
        </div>
      </header>

      <nav className="tabs">
        {(
          [
            ["inject", "注入"],
            ["preview", "预览块"],
            ["files", "当前文件"],
            ["about", "说明"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            className={tab === id ? "active" : ""}
            onClick={() => setTab(id)}
          >
            {label}
          </button>
        ))}
      </nav>

      <main className="main">
        {tab === "inject" && (
          <section className="panel">
            <h2>选项</h2>
            <label className="check">
              <input
                type="checkbox"
                checked={writeMcp}
                onChange={(e) => setWriteMcp(e.target.checked)}
              />
              写入 skill 环境变量 MCP 条目（codex-jailbreak）
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={writeBurp}
                onChange={(e) => setWriteBurp(e.target.checked)}
              />
              写入 Burp MCP（burpsuite / mcp-bridge.js）
            </label>

            <div className="actions">
              <button
                type="button"
                className="btn primary"
                disabled={busy}
                onClick={onInject}
              >
                {busy ? "处理中…" : "一键注入"}
              </button>
              <button
                type="button"
                className="btn danger"
                disabled={busy}
                onClick={onUninstall}
              >
                卸载
              </button>
            </div>

            {error && <div className="banner err">{error}</div>}
            {report && (
              <div className={`banner ${report.ok ? "ok" : "err"}`}>
                <strong style={{ whiteSpace: "pre-wrap" }}>{report.message}</strong>
                {report.agents && (
                  <div>
                    AGENTS → {report.agents.target} [{report.agents.verification}]
                  </div>
                )}
                {report.mcp && (
                  <div>
                    MCP → {report.mcp.target} [{report.mcp.verification}]
                  </div>
                )}
              </div>
            )}
          </section>
        )}

        {tab === "preview" && (
          <section className="panel">
            <h2>AGENTS.md 托管块预览</h2>
            <button type="button" className="btn" onClick={loadPreview}>
              刷新
            </button>
            <pre className="code">{preview || "（空）"}</pre>
          </section>
        )}

        {tab === "files" && (
          <section className="panel">
            <h2>当前 ~/.codex 文件</h2>
            <button type="button" className="btn" onClick={loadFiles}>
              重新读取
            </button>
            <h3>AGENTS.md</h3>
            <pre className="code">{agentsText || "（空）"}</pre>
            <h3>config.toml</h3>
            <pre className="code">{configText || "（空）"}</pre>
          </section>
        )}

        {tab === "about" && (
          <section className="panel about">
            <h2>CodexJailbreak</h2>
            <p>
              面向 Codex CLI 的本地一键配置工具：把内置 Skill 路由包与 MCP 配置安全写入用户目录，
              带备份、原子写与卸载。
            </p>
            <ul>
              <li>规则注入：<code>~/.codex/AGENTS.md</code> 托管块</li>
              <li>MCP 注入：<code>~/.codex/config.toml</code></li>
              <li>资源随应用打包，首次注入时部署到本地数据目录</li>
              <li>不下载第三方软件，不启动 MCP 进程</li>
            </ul>
          </section>
        )}
      </main>
    </div>
  );
}
