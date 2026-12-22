use serde::{Deserialize, Serialize};

/// Represents a message in the conversation.
#[derive(Debug, Serialize, Clone)]
pub struct Message {
    pub role: &'static str,
    pub content: String,
}

/// Represents a chat request payload.
#[derive(Clone, Serialize)]
pub struct ChatPayload {
    pub model: String,
    pub messages: Vec<Message>,
    pub temperature: f32,
    pub max_tokens: i32,
    pub stream: bool,
}

/// Represents the response from a chat API.
#[derive(Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
}

#[derive(Deserialize)]
pub struct Choice {
    #[serde(rename = "message")]
    pub message: MessageContent,
}

#[derive(Deserialize)]
pub struct MessageContent {
    pub content: String,
}

/// Send a chat request including conversation history.
pub fn chat_send(
    config: &crate::config::Config,
    client: &reqwest::blocking::Client,
    conversation: &Vec<Message>,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = ChatPayload {
        model: config.model.clone(),
        messages: conversation.clone(),
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        stream: false,
    };

    let response = client
        .post(format!("{}/v1/chat/completions", config.base_url))
        .json(&payload)
        .send()?
        .json::<ChatResponse>()?;

    Ok(response
        .choices
        .first()
        .ok_or("Empty response")?
        .message
        .content
        .clone())
}

/// Make an LLM API call using the loaded config.
/// Includes a system prompt message at the start of the conversation.
pub fn llm_response(
    config: &crate::config::Config,
    client: &reqwest::blocking::Client,
    input: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = ChatPayload {
        model: config.model.clone(),
        messages: vec![
            Message {
                role: "system",
                content: config.system_prompt.clone(),
            },
            Message {
                role: "user",
                content: input.to_string(),
            },
        ],
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        stream: false,
    };

    let response = client
        .post(format!("{}/v1/chat/completions", config.base_url))
        .json(&payload)
        .send()?
        .json::<ChatResponse>()?;

    Ok(response
        .choices
        .first()
        .ok_or("Empty response")?
        .message
        .content
        .clone())
}
