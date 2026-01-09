use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::tool::Tool;

#[derive(Deserialize)]
struct ToolsConfig {
    tool: Vec<ToolConfig>,
}

#[derive(Deserialize)]
struct ToolConfig {
    name: String,
    script: String,
}

pub fn load_tools<P: AsRef<Path>>(path: P) -> Result<Vec<Tool>, String> {
    let path_ref = path.as_ref();
    let contents = fs::read_to_string(path_ref)
        .map_err(|err| format!("failed to read {}: {err}", path_ref.display()))?;
    let config: ToolsConfig =
        toml::from_str(&contents).map_err(|err| format!("invalid tools config: {err}"))?;
    if config.tool.is_empty() {
        return Err("tools config contains no entries".to_string());
    }
    Ok(config
        .tool
        .into_iter()
        .map(|tool| Tool {
            name: tool.name,
            script: tool.script,
        })
        .collect())
}
