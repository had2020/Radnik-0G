use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

/// Represents the application configuration.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: i32,
    pub system_prompt: String,
}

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
    pub fn save(&self) {
        save_config(self);
    }
}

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
pub fn save_config(config: &Config) {
    let path = Config::config_dir().join("config.json");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent); // Ignore AlreadyExists
    }
    let json = serde_json::to_string_pretty(config).expect("Failed to serialize config");
    fs::write(&path, json).expect("Failed to write config file");
    println!("Config saved to: {}", path.display());
}
