use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

// ─── Configuration ─────────────────────────────────────────────────────────

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize, Clone)]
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

#[derive(Serialize, Clone)]
struct Message {
    role: &'static str,
    content: String,
}

#[derive(Clone, Serialize)]
struct ChatPayload {
    model: String,
    messages: Vec<Message>,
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
#[allow(dead_code)]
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

// ─── Chat Loop ──────────────────────────────────────────────────────────────

/// Build a chat payload with the full conversation history.
fn build_payload(config: &Config, messages: Vec<Message>) -> ChatPayload {
    ChatPayload {
        model: config.model.clone(),
        messages,
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        stream: false,
    }
}

/// Send a chat request including conversation history.
fn chat_send(
    config: &Config,
    client: &reqwest::blocking::Client,
    conversation: &Vec<Message>,
) -> Result<String, Box<dyn std::error::Error>> {
    let payload = build_payload(config, conversation.clone());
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

/// Read a single line from stdin, returning None if EOF or error occurs.
fn read_line() -> Option<String> {
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_ok() {
        let trimmed = line.trim().to_string();
        if trimmed.is_empty() {
            return None; // EOF or empty input
        }
        Some(trimmed)
    } else {
        None
    }
}

/// Read a non-empty line from stdin.
fn read_non_empty_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    read_line().unwrap_or_default()
}

/// Read an integer value from stdin.
fn read_int(prompt: &str) -> Result<i32, String> {
    let input = read_non_empty_line(prompt);
    input.parse::<i32>().map_err(|e| format!("{}", e))
}

/// Read a float value from stdin.
fn read_float(prompt: &str) -> Result<f32, String> {
    let input = read_non_empty_line(prompt);
    input.parse::<f32>().map_err(|e| format!("{}", e))
}

/// Interactive config menu.
/// Returns true if changes were made and saved, false otherwise.
fn config_menu(config: &mut Config) {
    let client = reqwest::blocking::Client::new();

    loop {
        println!("\n⚙️  Config Menu");
        println!("──────────────────────────────────────");
        println!("  Current Settings:");
        println!("  base_url          : {}", config.base_url);
        println!("  model             : {}", config.model);
        println!("  temperature       : {}", config.temperature);
        println!("  max_tokens        : {}", config.max_tokens);
        println!("  system_prompt     : {}", config.system_prompt);
        println!("──────────────────────────────────────");

        // Try to list available models from the API
        print!("Available models (from API): ");
        io::stdout().flush().unwrap();
        let models = fetch_available_models(&client, &config.base_url);
        eprintln!("DEBUG: models count = {}", models.len());
        if models.is_empty() {
            println!("(unable to fetch models)\nCurrent model: {}", config.model);
        } else {
            println!("\n{} models available:", models.len());
            for (i, model) in models.iter().enumerate() {
                println!("  {}. {}", i + 1, model);
            }
            println!("  0. (back / skip)");
        }
        println!("──────────────────────────────────────");
        println!("  Commands:");
        println!("  1. edit url        - change the API endpoint");
        println!("  2. edit model      - select a model from available models");
        println!("  3. edit temperature - change temperature (0.0 - 2.0)");
        println!("  4. edit max_tokens  - change max tokens");
        println!("  5. edit system_prompt - change the system prompt");
        println!("  6. save            - save current config to disk");
        println!("  7. reset           - reset to defaults");
        println!("  0. back            - return to chat without saving");
        println!("──────────────────────────────────────");
        print!("Enter command: ");
        io::stdout().flush().unwrap();

        let input = read_line();
        if input.is_none() {
            return; // EOF - exit config menu
        }
        let input = input.unwrap();

        match input.as_str() {
            "1" | "edit url" => {
                println!("Current URL: {}", config.base_url);
                print!("Enter new URL (or 'cancel'): ");
                io::stdout().flush().unwrap();
                let new_url = read_non_empty_line("");
                if !new_url.is_empty() && new_url != "cancel" {
                    config.base_url = new_url;
                    println!("URL updated.");
                }
            }
            "2" | "edit model" => {
                if models.is_empty() {
                    println!("No models available from API.");
                    println!("Current model: {}", config.model);
                    println!("Hint: You can type any model ID directly.");
                    print!("Enter model name (or 'cancel'): ");
                    io::stdout().flush().unwrap();
                    let input = read_non_empty_line("");
                    if !input.is_empty() && input != "cancel" {
                        config.model = input;
                        println!("Model updated to: {}", config.model);
                    }
                } else {
                    print!("Enter model number (0 to skip): ");
                    io::stdout().flush().unwrap();
                    let input = read_non_empty_line("");
                    if let Ok(index) = input.parse::<usize>() {
                        if index > 0 && index <= models.len() {
                            config.model = models[index - 1].clone();
                            println!("Model updated to: {}", config.model);
                        } else if index == 0 {
                            // Skip, don't change model
                            println!("No model selected.");
                        } else {
                            println!("Invalid selection.");
                        }
                    } else {
                        // If not a valid number, treat as model name
                        if !input.is_empty() && input != "cancel" {
                            config.model = input;
                            println!("Model updated.");
                        }
                    }
                }
            }
            "3" | "edit temperature" => {
                println!("Current temperature: {}", config.temperature);
                print!("Enter new temperature (0.0 - 2.0, or 'cancel'): ");
                io::stdout().flush().unwrap();
                let input = read_non_empty_line("");
                if input.is_empty() || input == "cancel" {
                    // Skip
                } else if let Ok(temp) = input.parse::<f32>() {
                    if temp >= 0.0 && temp <= 2.0 {
                        config.temperature = temp;
                        println!("Temperature updated to: {}", temp);
                    } else {
                        println!("Temperature must be between 0.0 and 2.0.");
                    }
                } else {
                    println!("Invalid temperature.");
                }
            }
            "4" | "edit max_tokens" => {
                println!("Current max_tokens: {}", config.max_tokens);
                print!("Enter new max_tokens (or 'cancel'): ");
                io::stdout().flush().unwrap();
                let input = read_non_empty_line("");
                if input.is_empty() || input == "cancel" {
                    // Skip
                } else if let Ok(tokens) = input.parse::<i32>() {
                    if tokens > 0 {
                        config.max_tokens = tokens;
                        println!("Max tokens updated to: {}", tokens);
                    } else {
                        println!("max_tokens must be positive.");
                    }
                } else {
                    println!("Invalid max_tokens.");
                }
            }
            "5" | "edit system_prompt" => {
                println!("Current system prompt:");
                println!("{}", config.system_prompt);
                print!("Enter new system prompt (or 'cancel'): ");
                io::stdout().flush().unwrap();
                let input = read_non_empty_line("");
                if !input.is_empty() && input != "cancel" {
                    config.system_prompt = input;
                    println!("System prompt updated.");
                }
            }
            "6" | "save" => {
                config.save();
                println!("Config saved!");
            }
            "7" | "reset" => {
                *config = Config::default();
                println!("Config reset to defaults.");
                config.save();
            }
            "0" | "back" => {
                return; // Exit config menu, return to chat
            }
            _ => {
                println!("Unknown command. Try again.");
            }
        }
    }
}

/// Fetch available models from the API.
fn fetch_available_models(client: &reqwest::blocking::Client, base_url: &str) -> Vec<String> {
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

/// Interactive REPL chat loop.
fn chat_loop(mut config: Config, client: reqwest::blocking::Client) {
    let mut conversation: Vec<Message> = vec![Message {
        role: "system",
        content: config.system_prompt.clone(),
    }];

    println!("\n💬 Chat started (type 'config' to edit settings, or 'quit'/'exit' to leave)\n");

    let stdin = std::io::stdin();
    loop {
        print!("You: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() || input.is_empty() {
            break;
        }

        let input = input.trim().to_string();
        if input == "quit" || input == "exit" {
            println!("\nGoodbye!");
            break;
        }

        // Check for config command
        if input == "config" {
            // Create a new Config instance for the menu (we need a mutable reference)
            let mut config_for_menu = config.clone();
            config_menu(&mut config_for_menu);

            // Reload config from disk (in case changes were saved)
            config = Config::load();

            // Update the system prompt in the conversation if it changed
            // Remove the old system prompt message and add the new one
            if let Some(idx) = conversation.iter().position(|m| m.role == "system") {
                conversation.remove(idx);
                conversation.insert(
                    0,
                    Message {
                        role: "system",
                        content: config.system_prompt.clone(),
                    },
                );
            }
            continue; // Go back to the main loop
        }

        // Add user message to conversation
        conversation.push(Message {
            role: "user",
            content: input,
        });

        // Send to LLM
        let response =
            chat_send(&config, &client, &conversation).expect("Failed to get response from LLM");

        // Clone the response before adding to conversation
        let response_text = response.clone();

        // Add assistant response to conversation
        conversation.push(Message {
            role: "assistant",
            content: response,
        });

        println!("\n{}", response_text);
        println!();
    }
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

    chat_loop(config, client);
}
