use serde::{Deserialize, Serialize};
use toml_edit::{Array, DocumentMut, Item, Table, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerSpec {
    pub key: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
}

/// Merge one or more MCP servers. Existing same key is left untouched (no overwrite).
pub fn merge_mcp_specs(existing: &str, specs: &[McpServerSpec]) -> Result<String, String> {
    let mut doc: DocumentMut = if existing.trim().is_empty() {
        DocumentMut::new()
    } else {
        existing
            .parse()
            .map_err(|e: toml_edit::TomlError| e.to_string())?
    };

    if !doc.contains_key("mcp_servers") {
        doc["mcp_servers"] = Item::Table(Table::new());
    }
    let table = doc["mcp_servers"]
        .as_table_mut()
        .ok_or_else(|| "mcp_servers must be a TOML table".to_string())?;

    for spec in specs {
        if table.contains_key(&spec.key) {
            continue;
        }
        let mut server = Table::new();
        server["command"] = Item::Value(Value::from(spec.command.as_str()));
        if !spec.args.is_empty() {
            let mut arr = Array::new();
            for a in &spec.args {
                arr.push(a.as_str());
            }
            server["args"] = Item::Value(Value::Array(arr));
        }
        if let Some(cwd) = &spec.cwd {
            server["cwd"] = Item::Value(Value::from(cwd.as_str()));
        }
        if !spec.env.is_empty() {
            let mut env = Table::new();
            for (k, v) in &spec.env {
                env[k.as_str()] = Item::Value(Value::from(v.as_str()));
            }
            server.insert("env", Item::Table(env));
        }
        table.insert(&spec.key, Item::Table(server));
    }
    Ok(doc.to_string())
}

pub fn remove_mcp_servers(existing: &str, keys: &[&str]) -> Result<String, String> {
    if existing.trim().is_empty() {
        return Ok(String::new());
    }
    let mut doc: DocumentMut = existing
        .parse()
        .map_err(|e: toml_edit::TomlError| e.to_string())?;
    if let Some(table) = doc["mcp_servers"].as_table_mut() {
        for k in keys {
            table.remove(k);
        }
    }
    Ok(doc.to_string())
}

