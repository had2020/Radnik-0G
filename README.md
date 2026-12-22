# Radnik-0G

A lightweight CLI chat interface for interacting with local LLMs (e.g., `ollama`, `llama.cpp`, `text-generation-webui`).

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (to build the project)
- A local LLM server running (e.g., `ollama serve`)

## Quick Start

```bash
# Build and run
cargo run
```

On first run, a `~/.config/radnik-0g/config.json` file will be created with default settings.

## Configuration

The application uses a JSON config file. Default values:

```json
{
  "base_url": "http://localhost:1234",
  "model": "qwen2.5-1.5b-instruct-mlx",
  "temperature": 0.8,
  "max_tokens": 2048,
  "system_prompt": "You are Radnik, a lightweight AI agent harness. You are helpful, concise, and direct. You respond in markdown format when appropriate."
}
```

### Editing the config

1. Edit the config file directly:
   ```bash
   ~/.config/radnik-0g/config.json
   ```

2. Or modify individual fields programmatically. The file is plain JSON.

### Key settings

| Setting       | Description                          | Default                  |
| ------------- | ------------------------------------ | -------------------------- |
| `base_url`    | URL of your LLM server               | `http://localhost:1234`    |
| `model`       | Model name to use                    | `qwen2.5-1.5b-instruct-mlx` |
| `temperature` | Sampling temperature (0–1)         | `0.8`                       |
| `max_tokens`  | Maximum tokens per response        | `2048`                      |
| `system_prompt` | System prompt sent with every request | (see above)              |

## Usage

When running, type your message and press Enter. The chat preserves conversation context across turns.

Type `quit` or `exit` to close.

## Building

```bash
cargo build --release
```

The binary will be at `target/release/radnik-0g`.
