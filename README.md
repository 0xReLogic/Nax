# Ghost Typer

Smart typing simulator with automatic code formatting. Helps simulate natural typing behavior with variable speed and intelligent pauses.

## Features

- **Clipboard Monitoring**: Auto-detects when you copy code
- **Human-like Typing**: 
  - ~70 WPM typing speed (adjustable)
  - Random variance: 120-220ms per character
  - Natural rhythm for realistic simulation
  - Smart IDE auto-indent bypass
- **Auto Code Formatting**: Detects language and formats with:
  - JavaScript/TypeScript: Prettier
  - Python: Black
  - Rust: rustfmt
  - Go: gofmt
- **Hotkey Control**: Ctrl+Shift+K to trigger typing
- **Emergency Stop**: Press ESC to stop typing immediately
- **Auto-Exit**: Program exits automatically after typing completes
- **Configurable**: Edit `config.toml` to customize behavior

## Installation

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Linux system deps (required for build/test)
sudo apt-get install -y libx11-dev libxtst-dev libxdo-dev libxi-dev

# Optional: Install formatters
npm install -g prettier      # For JavaScript/TypeScript
pip install black            # For Python
rustup component add rustfmt # For Rust
```

### Build

```bash
cargo build --release
```

The binary will be in `target/release/ghost-typer`

## Usage

1. **Start the program**:
   ```bash
   cargo run --release
   ```

2. **Copy code** from anywhere (AI, documentation, etc.)

3. **Position cursor** where you want to type

4. **Press Ctrl+Shift+K** to start typing

5. **Press ESC** if you need to stop

6. **Program auto-exits** after typing is complete

## Configuration

Edit `config.toml` to customize behavior:

```toml
trigger_key = "v"

# Slow phase (simulating thinking)
slow_phase_duration_chars = 50
slow_phase_min_delay_ms = 80
slow_phase_max_delay_ms = 150

# Medium phase (getting into flow)
medium_phase_duration_chars = 150
medium_phase_min_delay_ms = 40
medium_phase_max_delay_ms = 80

# Fast phase (full speed)
fast_phase_min_delay_ms = 20
fast_phase_max_delay_ms = 45

# Special character delays
newline_delay_ms = 100
special_char_delay_ms = 50

# Formatting
enable_formatting = true
prettier_enabled = true
black_enabled = true
rustfmt_enabled = true
```

## How It Works

1. **Clipboard Monitor** polls clipboard every 100ms
2. **Language Detection** analyzes code patterns
3. **Auto Formatting** runs appropriate formatter
4. **Natural Typing** simulates human typing with:
   - ~70 WPM (350 CPM) average speed
   - 120-220ms random delay per character
   - Home key bypass for IDE auto-indent
   - Character-by-character typing
5. **Keyboard Simulation** sends actual keystrokes
6. **Auto-Exit** after typing completes

## Platform Support

- **Linux**: Full support with X11/Wayland
- **Windows**: Requires running as administrator for global hotkeys
- **macOS**: Requires accessibility permissions

## Safety Features

- Emergency stop (ESC key)
- 1-second countdown before typing starts
- Visual progress indicator with percentage
- Auto-exit after completion (prevents loops)
- IDE auto-indent bypass (clean output)
- No clipboard pollution

## Tips

- Test in a safe environment first
- Adjust timing in config if typing feels unnatural
- Keep ESC key accessible for emergency stops
- Formatters are optional - disable if causing issues

## Architecture

```
ghost-typer/
├── src/
│   ├── main.rs         # Entry point and hotkey handler
│   ├── clipboard.rs    # Clipboard monitoring
│   ├── formatter.rs    # Language detection and formatting
│   ├── typer.rs        # Typing simulation engine
│   ├── timing.rs       # Speed calculation with variance
│   └── config.rs       # Configuration management
├── Cargo.toml
└── config.toml         # User configuration
```

## Limitations

- Some proctoring software may detect keyboard automation
- Formatting requires external tools to be installed
- Global hotkeys may require elevated permissions
- Not suitable for environments with strict anti-automation policies

## Development

```bash
# Run in debug mode
cargo run

# Run tests
cargo test

# Check code
cargo clippy

# Format code
cargo fmt
```

## License

MIT

## Disclaimer

This tool is for legitimate productivity purposes. Use responsibly and in accordance with your institution's or organization's policies.
