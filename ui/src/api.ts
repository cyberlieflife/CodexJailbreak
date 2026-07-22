import { invoke } from "@tauri-apps/api/core";

export interface DetectState {
  detected: boolean;
  codexRoot: string;
  agentsPath: string;
  configPath: string;
  agentsExists: boolean;
  configExists: boolean;
  reason: string;
  deployRoot: string;
  deployedSkillOk: boolean;
}

export interface FileWriteResult {
  target: string;
  backup?: string;
  writeStatus: string;
  verification: string;
  writeMethod: string;
  originalSha256?: string;
}

export interface InjectReport {
  ok: boolean;
  message: string;
  agents?: FileWriteResult;
  mcp?: FileWriteResult;
  skillRoot: string;
  mcpRoot: string;
  deployRoot: string;
}

export interface InjectRequest {
  bundleRoot?: string;
  skillRoot?: string;
  writeMcp?: boolean;
  writeBurpMcp?: boolean;
  customBlock?: string;
  redeployBundle?: boolean;
}

export const detectCodex = () => invoke<DetectState>("detect_codex");

export const injectCodex = (req: InjectRequest) =>
  invoke<InjectReport>("inject_codex", { req });

/** One-click: deploy bundled skill+mcp then inject Codex */
export const injectBundled = (writeMcp = true, writeBurpMcp = true) =>
  invoke<InjectReport>("inject_bundled", {
    args: { writeMcp, writeBurpMcp },
  });

export const uninstallCodex = (remove_mcp: boolean) =>
  invoke<InjectReport>("uninstall_codex", { remove_mcp });

export const previewBlock = (skill_root: string) =>
  invoke<string>("preview_block", { skill_root });

export const readAgents = () => invoke<string>("read_agents");
export const readConfig = () => invoke<string>("read_config");

export const validateSkillRoot = (path: string) =>
  invoke<boolean>("validate_skill_root", { path });

export const defaultSkillHint = () => invoke<string>("default_skill_hint");

export const bundledResourcesPath = () =>
  invoke<string | null>("bundled_resources_path");
