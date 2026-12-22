use std::io::{self, Write};
use std::time::Duration;

mod agent;
mod chat;
mod config;
mod config_menu;
mod tools;

/// Interactive REPL chat loop.
fn chat_loop(mut config: config::Config, client: reqwest::blocking::Client) {
    let mut conversation: Vec<chat::Message> = vec![chat::Message {
        role: "system",
        content: config.system_prompt.clone(),
    }];

    println!(
        "\n💬 Chat started (type 'config' to edit settings, or 'quit'/'exit' to leave)\n (or type 'help/?' for commands."
    );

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

        // Check for task command
        if input.starts_with("task:") {
            let task_description = &input[5..].trim();
            println!("\n🤖 Running agent task...");
            let result = agent::execute_agent_task(
                &config,
                &client,
                task_description,
                vec!["fetch".to_string(), "shell".to_string()],
            );
            match result {
                Ok(response) => {
                    println!("\nAgent response:\n{}", response);
                    conversation.push(chat::Message {
                        role: "assistant",
                        content: response,
                    });
                }
                Err(e) => {
                    println!("\nAgent error: {}", e);
                    conversation.push(chat::Message {
                        role: "assistant",
                        content: format!("Error: {}", e),
                    });
                }
            }
            continue; // Go back to the main loop
        }

        // Check for config command
        if input == "config" {
            // Create a new Config instance for the menu (we need a mutable reference)
            let mut config_for_menu = config.clone();
            config_menu::config_menu(&mut config_for_menu);

            // Reload config from disk (in case changes were saved)
            config = config::Config::load();

            // Update the system prompt in the conversation if it changed
            // Remove the old system prompt message and add the new one
            if let Some(idx) = conversation.iter().position(|m| m.role == "system") {
                conversation.remove(idx);
                conversation.insert(
                    0,
                    chat::Message {
                        role: "system",
                        content: config.system_prompt.clone(),
                    },
                );
            }
            continue; // Go back to the main loop
        }

        // Check for help command
        if input == "help" || input == "?" {
            println!("\n📖 Available Commands:");
            println!("───────────────────────────────────────────────────────────────");
            println!("  Chat:");
            println!("  help / ?        - Show this help message");
            println!("  config          - Open config menu (edit settings, model, etc.)");
            println!("  quit / exit     - Exit the chat");
            println!("───────────────────────────────────────────────────────────────");
            println!("  Agent Tasks:");
            println!("  task: <command> - Run an agent task with tools (fetch, shell)");
            println!("                    Examples:");
            println!("      task: fetch https://example.com");
            println!("      task: shell command 'ls -la'");
            println!("───────────────────────────────────────────────────────────────");
            println!("  Configuration:");
            println!("  base_url        - API endpoint URL");
            println!("  model           - Model name for LLM");
            println!("  temperature     - Sampling temperature (0.0 - 2.0)");
            println!("  max_tokens      - Maximum tokens for response");
            println!("  system_prompt   - System prompt for the agent");
            println!("───────────────────────────────────────────────────────────────");
            println!("  Available Tools:");
            println!("  fetch           - Fetch URL content");
            println!("  shell           - Execute shell command");
            println!("───────────────────────────────────────────────────────────────");
            continue; // Skip sending to LLM
        }

        // Add user message to conversation
        conversation.push(chat::Message {
            role: "user",
            content: input,
        });

        // Send to LLM
        let response = chat::chat_send(&config, &client, &conversation)
            .expect("Failed to get response from LLM");

        // Clone the response before adding to conversation
        let response_text = response.clone();

        // Add assistant response to conversation
        conversation.push(chat::Message {
            role: "assistant",
            content: response,
        });

        println!("\n{}", response_text);
        println!();
    }
}

fn main() {
    let config = config::Config::load();
    println!(
        "Config loaded from: {}",
        config::Config::config_dir().display()
    );
    println!("  base_url         = {}", config.base_url);
    println!("  model            = {}", config.model);
    println!("  temperature      = {}", config.temperature);
    println!("  max_tokens       = {}", config.max_tokens);
    println!("  system_prompt    = {}", config.system_prompt);

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(2560000))
        .build()
        .unwrap();

    chat_loop(config, client);
}
