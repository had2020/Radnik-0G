use serde::Serialize;
use std::time::Duration;

#[derive(Serialize)]
struct Message<'a> {
    role: &'static str,
    content: &'a str,
}

#[derive(Serialize)]
struct ChatPayload<'a> {
    model: &'static str,
    messages: [Message<'a>; 1],
    temperature: f32,
    max_tokens: i32,
    stream: bool,
}

use serde::Deserialize;

#[derive(Deserialize)]
struct ChatResponse {
    choices: [Choice; 1],
}

#[derive(Deserialize)]
struct Choice {
    message: MessageContent,
}

#[derive(Deserialize)]
struct MessageContent {
    content: String,
}

pub fn llm_response(
    client: &reqwest::blocking::Client,
    input: &str,
    max_tokens: i32,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = ChatPayload {
        model: "google/gemma-4-e2b",
        messages: [Message {
            role: "user",

            content: input,
        }],
        temperature: 0.8,
        max_tokens: max_tokens,
        stream: false,
    };

    let response = client
        .post("http://localhost:1234/v1/chat/completions")
        .json(&payload)
        .send()?
        .json::<ChatResponse>()?;

    Ok(response.choices[0].message.content.clone())
}

fn main() {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(2560000))
        .build()
        .unwrap();

    println!("{}", llm_response(&client, "Say Hello World!", 50).unwrap());
}
