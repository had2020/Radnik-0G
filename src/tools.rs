use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Represents a tool definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// Represents a tool call from the LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

/// Represents the result of calling a tool.
#[derive(Debug, Serialize, Deserialize)]
pub struct ToolResult {
    pub call_id: String,
    pub result: String,
}

/// Fetch tool - fetches content from a URL.
pub fn fetch_tool(arguments: &Value, client: &reqwest::blocking::Client) -> String {
    let url = arguments.get("url").and_then(|v| v.as_str()).unwrap_or("");
    if url.is_empty() {
        return "{\"error\": \"missing_url\"}".to_string();
    }

    let response = client.get(url).send();
    match response {
        Ok(resp) => {
            let status = resp.status();
            if !status.is_success() {
                format!(
                    "{{\"status\": {}, \"content\": \"{}\"}}",
                    status,
                    resp.text().unwrap_or_default()
                )
            } else {
                format!(
                    "{{\"status\": {}, \"content\": \"{}\"}}",
                    status,
                    resp.text().unwrap_or_default()
                )
            }
        }
        Err(e) => format!("{{\"error\": \"{}\"}}", e),
    }
}

/// Shell tool - runs a shell command and returns the output.
pub fn shell_tool(arguments: &Value) -> String {
    let command = arguments
        .get("command")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if command.is_empty() {
        return "{\"error\": \"missing command\"}".to_string();
    }

    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .output();

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            format!(
                "{{\"exit_code\": {}, \"stdout\": {}, \"stderr\": {}}}",
                output.status.code().unwrap_or(-1),
                serde_json::to_string(&stdout).unwrap_or_default(),
                serde_json::to_string(&stderr).unwrap_or_default()
            )
        }
        Err(e) => format!("{{\"error\": \"{}\"}}", e),
    }
}

/// Execute a tool and return the result.
pub fn execute_tool(
    tool_name: &str,
    arguments: &Value,
    client: &reqwest::blocking::Client,
) -> Result<String, Box<dyn std::error::Error>> {
    match tool_name {
        "fetch" => Ok(fetch_tool(arguments, client)),
        "shell" => Ok(shell_tool(arguments)),
        _ => Ok(format!("{{\"error\": \"unknown tool: {}\"}}", tool_name)),
    }
}

/// Extract tool calls from an LLM response.
/// Supports JSON-formatted tool calls and multiple formats.
pub fn extract_tool_calls(response: &str) -> Vec<ToolCall> {
    let mut calls = Vec::new();

    // Try to find JSON-formatted tool calls
    if let Some(start) = response.find("{") {
        if let Some(end) = response.rfind("}") {
            if end >= start {
                let json_str = &response[start..=end];
                // Try parsing as a single tool call
                if let Ok(tool_call) = serde_json::from_str::<ToolCall>(json_str) {
                    calls.push(tool_call);
                    return calls;
                }

                // Try to find multiple tool calls by looking for patterns
                if let Ok(parsed) = serde_json::from_str::<Value>(json_str) {
                    if let Ok(tc) = serde_json::from_value::<ToolCall>(parsed.clone()) {
                        calls.push(tc);
                    }
                }
            }
        }
    }

    // Default fallback: look for common tool call patterns
    if response.contains("fetch") || response.contains("shell") {
        let name = if response.contains("fetch") {
            "fetch"
        } else if response.contains("shell") {
            "shell"
        } else {
            "unknown"
        };

        let id = format!("call_{}", calls.len() + 1);
        calls.push(ToolCall {
            id,
            name: name.to_string(),
            arguments: Value::Object(serde_json::Map::new()),
        });
    }

    calls
}

/// Check if the response contains tool calls.
pub fn has_tool_calls(response: &str) -> bool {
    !extract_tool_calls(response).is_empty()
}
