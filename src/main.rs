use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

// ─── Configuration ─────────────────────────────────────────────────────────

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
struct Config {
    base_url: String,
    model: String,
    temperature: f32,
    max_tokens: i32,
    system_prompt: String,
}

#[allow(dead_code)]
impl Config {
    /// Return the path to the config directory.
    pub fn config_dir() -> std::path::PathBuf {
        let repo_root = env::var("CARGO_MANIFEST_DIR")
            .map(|p| PathBuf::from(p))
            .unwrap_or_else(|_| env::current_dir().unwrap());
        repo_root.join(".config")
    }

    /// Load config from disk, creating a default file if it doesn't exist.
    pub fn load() -> Self {
        let config_path = Self::config_dir().join("config.json");

        if config_path.exists() {
            let contents = fs::read_to_string(&config_path).expect("Failed to read config file");
            serde_json::from_str(&contents).expect("Failed to parse config file")
        } else {
            let default_config = Config::default();
            save_config(&default_config);
            default_config
        }
    }

    /// Persist this config to disk.
    #[allow(dead_code)]
    pub fn save(&self) {
        save_config(self);
    }
}

#[allow(dead_code)]
impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:1234".into(),
            model: "qwen2.5-1.5b-instruct-mlx".into(),
            temperature: 0.8,
            max_tokens: 2048,
            system_prompt: String::from(
                "You are Radnik, a lightweight AI agent harness. ".to_owned()
                    + &"You are helpful, concise, and direct. ".to_owned()
                    + "You respond in markdown format when appropriate.",
            ),
        }
    }
}

/// Save the config to disk, creating parent directories if needed.
fn save_config(config: &Config) {
    let path = Config::config_dir().join("config.json");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent); // Ignore AlreadyExists
    }
    let json = serde_json::to_string_pretty(config).expect("Failed to serialize config");
    fs::write(&path, json).expect("Failed to write config file");
    println!("Config saved to: {}", path.display());
}

// ─── LLM Client ────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct Message<'a> {
    role: &'static str,
    content: &'a str,
}

#[derive(Serialize)]
struct ChatPayload<'a> {
    model: String,
    messages: Vec<Message<'a>>,
    temperature: f32,
    max_tokens: i32,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(rename = "message")]
    message: MessageContent,
}

#[derive(Deserialize)]
struct MessageContent {
    content: String,
}

#[allow(private_interfaces)]
/// Make an LLM API call using the loaded config.
/// Includes a system prompt message at the start of the conversation.
pub fn llm_response(
    config: &Config,
    client: &reqwest::blocking::Client,
    input: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = ChatPayload {
        model: config.model.clone(),
        messages: vec![
            Message {
                role: "system",
                content: &config.system_prompt,
            },
            Message {
                role: "user",
                content: input,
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

// ─── Main ───────────────────────────────────────────────────────────────────

fn main() {
    let config = Config::load();
    println!("Config loaded from: {}", Config::config_dir().display());
    println!("  base_url         = {}", config.base_url);
    println!("  model           = {}", config.model);
    println!("  temperature     = {}", config.temperature);
    println!("  max_tokens      = {}", config.max_tokens);
    println!("  system_prompt   = {}", config.system_prompt);

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(2560000))
        .build()
        .unwrap();

    let response = llm_response(&config, &client, "Hello, world!").unwrap();
    println!("{}", response);
}
