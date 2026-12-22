use std::io::{self, Write};

use crate::config::Config;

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

/// Interactive config menu.
pub fn config_menu(config: &mut Config) {
    // Try to list available models from the API
    let client = reqwest::blocking::Client::new();
    let models = crate::agent::fetch_available_models(&client, &config.base_url);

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
