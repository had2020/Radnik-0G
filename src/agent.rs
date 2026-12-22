use serde::{Deserialize, Serialize};

use crate::chat::chat_send;
use crate::tools::{execute_tool, extract_tool_calls, has_tool_calls};

/// Represents a task that can be executed by an agent.
#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String, // pending, running, completed, failed
    pub result: String,
}

/// Represents an agent that can execute tasks.
#[derive(Debug, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tools: Vec<String>, // tool names this agent has access to
}

/// Execute a task using tools and return the result.
/// Supports completion detection via structured responses and auto-compaction.
pub fn execute_agent_task(
    config: &crate::config::Config,
    client: &reqwest::blocking::Client,
    task_description: &str,
    tool_names: Vec<String>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut conversation: Vec<crate::chat::Message> = vec![
        crate::chat::Message {
            role: "system",
            content: format!(
                "You are an AI agent with access to tools: {}. {}. You must complete the task fully before responding. If the task is complete, indicate completion explicitly. If more tools are needed, make tool calls. Respond with JSON containing tool calls if needed. If the task is complete, respond with the final answer.",
                tool_names.join(", "),
                "Use tool calls when appropriate. Complete the task when done."
            ),
        },
        crate::chat::Message {
            role: "user",
            content: task_description.to_string(),
        },
    ];

    let max_iterations = 10;
    for _ in 0..max_iterations {
        // Check if approaching token limit (compact when > 90% of max_tokens)
        let total_tokens: usize = conversation.iter().map(|m| m.content.len()).sum();
        if total_tokens > (config.max_tokens as f32 * 0.9) as usize {
            // Compact the conversation
            let compacted = compact_conversation(&conversation);
            conversation = compacted;
        }

        let response = chat_send(config, &client, &conversation)?;
        let response_text = response.clone();

        // Add assistant response to conversation
        conversation.push(crate::chat::Message {
            role: "assistant",
            content: response_text.clone(),
        });

        // Check if response contains tool calls
        if has_tool_calls(&response_text) {
            // Extract tool calls from the response
            let tool_calls = extract_tool_calls(&response_text);
            for tool_call in tool_calls {
                // Execute the tool
                let tool_result = execute_tool(&tool_call.name, &tool_call.arguments, client)?;
                conversation.push(crate::chat::Message {
                    role: "tool",
                    content: tool_result,
                });
            }
        } else {
            // No more tool calls, check if task is complete
            // Look for completion indicators in the response
            if is_task_complete(&response_text) {
                return Ok(response_text);
            }
            // Return the final response
            return Ok(response_text);
        }
    }

    // Return the final response after max iterations
    Ok(conversation.last().unwrap().content.clone())
}

/// Check if the task is complete by looking for completion indicators.
fn is_task_complete(response: &str) -> bool {
    let response_lower = response.to_lowercase();
    response_lower.contains("complete")
        || response_lower.contains("done")
        || response_lower.contains("finished")
        || response_lower.contains("result:")
        || response_lower.contains("answer:")
        || response_lower.contains("final:")
}

/// Compact the conversation when approaching token limits.
/// Keeps system prompt, recent messages, and compresses older ones.
fn compact_conversation(messages: &Vec<crate::chat::Message>) -> Vec<crate::chat::Message> {
    let mut compacted = messages.clone();

    // Keep system prompt and recent messages
    if compacted.len() > 10 {
        // Keep the system prompt and last 10 messages
        let mut to_keep = vec![compacted[0].clone()]; // system prompt
        to_keep.extend(compacted.iter().rev().take(10).cloned());
        compacted = to_keep;
    }

    compacted
}

/// Load available models from the API.
pub fn fetch_available_models(client: &reqwest::blocking::Client, base_url: &str) -> Vec<String> {
    let url = format!("{}/v1/models", base_url);
    let response = client.get(url).send();

    // Handle send error
    let resp = match response {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("DEBUG: failed to send request: {}", e);
            return Vec::new();
        }
    };

    let status = resp.status();
    let body = resp.text().unwrap_or_default();

    // Check if response is successful
    if !status.is_success() {
        eprintln!("DEBUG: API returned status: {}", status);
        return Vec::new();
    }

    // Try to parse JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&body);

    // Check for error response
    if let Ok(value) = &parsed {
        if let Some(err) = value.get("error") {
            eprintln!("DEBUG: API error: {}", err);
            return Vec::new();
        }
    }

    // Try to parse the response
    let parsed = parsed.unwrap_or(serde_json::Value::Null);

    // Handle OpenAI-compatible API response
    if let Some(data) = parsed.get("data") {
        if let Some(models_array) = data.as_array() {
            let models: Vec<String> = models_array
                .iter()
                .filter_map(|model| {
                    model
                        .get("id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                })
                .collect();
            if !models.is_empty() {
                eprintln!("DEBUG: parsed {} models", models.len());
                return models;
            }
        }
    }

    // Try alternative response format
    if let Some(models_array) = parsed.as_array() {
        let models: Vec<String> = models_array
            .iter()
            .filter_map(|model| {
                model
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        if !models.is_empty() {
            eprintln!("DEBUG: alternative format {} models", models.len());
            return models;
        }
    }

    eprintln!(
        "DEBUG: response body starts with: {}",
        &body[..body.len().min(100)]
    );
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_task_complete() {
        assert!(is_task_complete("The task is complete"));
        assert!(is_task_complete("Done! Here's the result"));
        assert!(is_task_complete("finished"));
        assert!(!is_task_complete("I need to call more tools"));
    }

    #[test]
    fn test_extract_tool_calls() {
        let response =
            r#"{"id": "call_1", "name": "fetch", "arguments": {"url": "https://example.com"}}"#;
        let calls = extract_tool_calls(response);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "fetch");
    }
}
